// Exports the decompiled body of every recovered function for the isolated
// save_scan target. Used by Ghidra headless through run_ghidra_export.py.
import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileResults;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.listing.Function;
import java.io.FileWriter;
import java.io.PrintWriter;
import java.util.Iterator;

public class AnalyzeSaveScan extends GhidraScript {
    @Override
    public void run() throws Exception {
        StringBuilder report = new StringBuilder();
        report.append("program: ").append(currentProgram.getName()).append("\n");
        report.append("language: ")
              .append(currentProgram.getLanguage().getLanguageID()).append("\n");

        DecompInterface decompiler = new DecompInterface();
        decompiler.openProgram(currentProgram);
        Iterator<Function> functions = currentProgram.getFunctionManager().getFunctions(true);
        int count = 0;
        while (functions.hasNext()) {
            Function function = functions.next();
            count++;
            report.append("=== ")
                  .append(function.getName()).append(" @ ")
                  .append(function.getEntryPoint()).append(" ===\n");
            DecompileResults results = decompiler.decompileFunction(function, 60, monitor);
            if (results.decompileCompleted()) {
                report.append(results.getDecompiledFunction().getC()).append("\n");
            } else {
                report.append("decompilation failed: ")
                      .append(results.getErrorMessage()).append("\n");
            }
        }
        report.insert(0, "functions: " + count + "\n");

        String[] args = getScriptArgs();
        if (args.length != 1) {
            throw new IllegalArgumentException("expected one output path argument");
        }
        try (PrintWriter writer = new PrintWriter(new FileWriter(args[0]))) {
            writer.print(report);
        }
        println("wrote " + args[0]);
    }
}
