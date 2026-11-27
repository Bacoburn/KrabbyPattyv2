// Derived from Mister Queen by Michael Fogleman. See misterqueen/LICENSE.md.
use std::sync::OnceLock;

pub type Bitboard = u64;

const BISHOP_DIRECTIONS: [(i8, i8); 4] = [(-1, -1), (-1, 1), (1, -1), (1, 1)];
const ROOK_DIRECTIONS: [(i8, i8); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
const KNIGHT_OFFSETS: [(i8, i8); 8] = [
    (-2, -1),
    (-2, 1),
    (2, -1),
    (2, 1),
    (-1, -2),
    (-1, 2),
    (1, -2),
    (1, 2),
];
const KING_OFFSETS: [(i8, i8); 8] = [
    (-1, -1),
    (0, -1),
    (1, -1),
    (-1, 0),
    (1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
];

pub const fn bit(square: u8) -> Bitboard {
    1 << square
}

pub fn pop_lsb(value: &mut Bitboard) -> Option<u8> {
    if *value == 0 {
        return None;
    }
    let square = value.trailing_zeros() as u8;
    *value &= *value - 1;
    Some(square)
}

fn inside(rank: i8, file: i8) -> bool {
    (0..8).contains(&rank) && (0..8).contains(&file)
}

fn leaper(square: usize, offsets: &[(i8, i8)]) -> Bitboard {
    let rank = (square / 8) as i8;
    let file = (square % 8) as i8;
    let mut result = 0;
    for &(dr, df) in offsets {
        let (r, f) = (rank + dr, file + df);
        if inside(r, f) {
            result |= bit((r * 8 + f) as u8);
        }
    }
    result
}

fn slide(square: usize, directions: &[(i8, i8)], occupied: Bitboard, omit_edges: bool) -> Bitboard {
    let rank = (square / 8) as i8;
    let file = (square % 8) as i8;
    let mut result = 0;
    for &(dr, df) in directions {
        let (mut r, mut f) = (rank + dr, file + df);
        while inside(r, f) {
            if omit_edges && !inside(r + dr, f + df) {
                break;
            }
            let target = bit((r * 8 + f) as u8);
            result |= target;
            if occupied & target != 0 {
                break;
            }
            r += dr;
            f += df;
        }
    }
    result
}

#[derive(Clone, Copy, Default)]
struct Magic {
    mask: Bitboard,
    factor: Bitboard,
    shift: u32,
    offset: usize,
}

impl Magic {
    fn index(self, occupied: Bitboard) -> usize {
        self.offset + (((occupied & self.mask).wrapping_mul(self.factor)) >> self.shift) as usize
    }
}

struct Sliders {
    entries: [Magic; 64],
    attacks: Vec<Bitboard>,
}

impl Sliders {
    fn new(factors: &[Bitboard; 64], directions: &[(i8, i8)]) -> Self {
        let mut entries = [Magic::default(); 64];
        let mut attacks = Vec::new();
        for (square, &factor) in factors.iter().enumerate() {
            let mask = slide(square, directions, 0, true);
            let bits = mask.count_ones();
            let entry = Magic {
                mask,
                factor,
                shift: 64 - bits,
                offset: attacks.len(),
            };
            attacks.resize(attacks.len() + (1 << bits), 0);
            let mut occupied = 0_u64;
            loop {
                let attack = slide(square, directions, occupied, false);
                let slot = &mut attacks[entry.index(occupied)];
                assert!(
                    *slot == 0 || *slot == attack,
                    "conflicting magic bitboard entries"
                );
                *slot = attack;
                occupied = occupied.wrapping_sub(mask) & mask;
                if occupied == 0 {
                    break;
                }
            }
            entries[square] = entry;
        }
        Self { entries, attacks }
    }

    fn attack(&self, square: u8, occupied: Bitboard) -> Bitboard {
        self.attacks[self.entries[usize::from(square)].index(occupied)]
    }
}

struct Attacks {
    king: [Bitboard; 64],
    knight: [Bitboard; 64],
    bishop: Sliders,
    rook: Sliders,
}

fn attacks() -> &'static Attacks {
    static ATTACKS: OnceLock<Attacks> = OnceLock::new();
    ATTACKS.get_or_init(|| Attacks {
        king: std::array::from_fn(|sq| leaper(sq, &KING_OFFSETS)),
        knight: std::array::from_fn(|sq| leaper(sq, &KNIGHT_OFFSETS)),
        bishop: Sliders::new(&MAGIC_BISHOP, &BISHOP_DIRECTIONS),
        rook: Sliders::new(&MAGIC_ROOK, &ROOK_DIRECTIONS),
    })
}

pub fn king(square: u8) -> Bitboard {
    attacks().king[usize::from(square)]
}

pub fn knight(square: u8) -> Bitboard {
    attacks().knight[usize::from(square)]
}

pub fn bishop(square: u8, occupied: Bitboard) -> Bitboard {
    attacks().bishop.attack(square, occupied)
}

pub fn rook(square: u8, occupied: Bitboard) -> Bitboard {
    attacks().rook.attack(square, occupied)
}

pub fn queen(square: u8, occupied: Bitboard) -> Bitboard {
    bishop(square, occupied) | rook(square, occupied)
}

pub struct Prng {
    w: u32,
    z: u32,
}

impl Prng {
    pub fn seeded(seed: u32) -> Self {
        Self { w: seed, z: seed }
    }

    pub fn next_u32(&mut self) -> u32 {
        self.z = 36969 * (self.z & 65535) + (self.z >> 16);
        self.w = 18000 * (self.w & 65535) + (self.w >> 16);
        (self.z << 16).wrapping_add(self.w)
    }

    fn next_bitboard(&mut self) -> Bitboard {
        let mut result = 0;
        for _ in 0..4 {
            result = (result << 16) | u64::from(self.next_u32() & 65535);
        }
        result
    }
}

struct HashKeys {
    side: u64,
    castle: [u64; 16],
    ep: [u64; 8],
    piece: [[u64; 64]; 23],
}

fn hash_keys() -> &'static HashKeys {
    static HASH_KEYS: OnceLock<HashKeys> = OnceLock::new();
    HASH_KEYS.get_or_init(|| {
        let mut rng = Prng {
            w: 0x8eeee9fb,
            z: 0x433072e9,
        };
        let side = rng.next_bitboard();
        let castle = std::array::from_fn(|_| rng.next_bitboard());
        let ep = std::array::from_fn(|_| rng.next_bitboard());
        let mut piece = [[0; 64]; 23];
        for square in 0..64 {
            for kind in 1..=6 {
                piece[kind][square] = rng.next_bitboard();
                piece[kind | 0x10][square] = rng.next_bitboard();
            }
        }
        HashKeys {
            side,
            castle,
            ep,
            piece,
        }
    })
}

pub fn side_key() -> u64 {
    hash_keys().side
}

pub fn castle_key(rights: u8) -> u64 {
    hash_keys().castle[usize::from(rights)]
}

pub fn en_passant_key(file: u8) -> u64 {
    hash_keys().ep[usize::from(file)]
}

pub fn piece_key(piece: u8, square: u8) -> u64 {
    hash_keys().piece[usize::from(piece)][usize::from(square)]
}

const MAGIC_BISHOP: [Bitboard; 64] = [
    0x010a0a1023020080,
    0x0050100083024000,
    0x8826083200800802,
    0x0102408100002400,
    0x0414242008000000,
    0x0414242008000000,
    0x0804230108200880,
    0x0088840101012000,
    0x0400420202041100,
    0x0400420202041100,
    0x1100300082084211,
    0x0000124081000000,
    0x0405040308000411,
    0x01000110089c1008,
    0x0030108805101224,
    0x0010808041101000,
    0x2410002102020800,
    0x0010202004098180,
    0x1104000808001010,
    0x274802008a044000,
    0x1400884400a00000,
    0x0082000048260804,
    0x4004840500882043,
    0x0081001040680440,
    0x4282180040080888,
    0x0044200002080108,
    0x2404c80a04002400,
    0x2020808028020002,
    0x0129010050304000,
    0x0008020108430092,
    0x005600450c884800,
    0x005600450c884800,
    0x001004501c200301,
    0xa408025880100100,
    0x1042080300060a00,
    0x4100a00801110050,
    0x11240100c40c0040,
    0x24a0281141188040,
    0x08100c4081030880,
    0x020c310201002088,
    0x006401884600c280,
    0x1204028210809888,
    0x8000a01402005002,
    0x041d8a021a000400,
    0x041d8a021a000400,
    0x000201a102004102,
    0x0408010842041282,
    0x000201a102004102,
    0x0804230108200880,
    0x0804230108200880,
    0x8001010402090010,
    0x0008000042020080,
    0x4200012002440000,
    0x80084010228880a0,
    0x4244049014052040,
    0x0050100083024000,
    0x0088840101012000,
    0x0010808041101000,
    0x1090c00110511001,
    0x2124000208420208,
    0x0800102118030400,
    0x0010202120024080,
    0x00024a4208221410,
    0x010a0a1023020080,
];

const MAGIC_ROOK: [Bitboard; 64] = [
    0x0080004000608010,
    0x2240100040012002,
    0x008008a000841000,
    0x0100204900500004,
    0x020008200200100c,
    0x40800c0080020003,
    0x0080018002000100,
    0x4200042040820d04,
    0x10208008a8400480,
    0x4064402010024000,
    0x2181002000c10212,
    0x5101000850002100,
    0x0010800400080081,
    0x0012000200300815,
    0x060200080e002401,
    0x4282000420944201,
    0x1040208000400091,
    0x0010004040002008,
    0x0082020020804011,
    0x0005420010220208,
    0x8010510018010004,
    0x05050100088a1400,
    0x0009008080020001,
    0x2001060000408c01,
    0x0060400280008024,
    0x9810401180200382,
    0x0200201200420080,
    0x0280300100210048,
    0x0000080080800400,
    0x0002010200081004,
    0x8089000900040200,
    0x0040008200340047,
    0x0400884010800061,
    0xc202401000402000,
    0x0800401301002004,
    0x4c43502042000a00,
    0x0004a80082800400,
    0xd804040080800200,
    0x060200080e002401,
    0x0203216082000104,
    0x0000804000308000,
    0x004008100020a000,
    0x1001208042020012,
    0x0400220088420010,
    0x8010510018010004,
    0x8009000214010048,
    0x6445006200130004,
    0x000a008402460003,
    0x0080044014200240,
    0x0040012182411500,
    0x0003102001430100,
    0x4c43502042000a00,
    0x1008000400288080,
    0x0806003008040200,
    0x4200020801304400,
    0x8100640912804a00,
    0x300300a043168001,
    0x0106610218400081,
    0x008200c008108022,
    0x0201041861017001,
    0x00020010200884e2,
    0x0205000e18440001,
    0x202008104a08810c,
    0x800a208440230402,
];
