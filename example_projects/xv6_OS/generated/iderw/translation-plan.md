1. Reject a buffer without its sleep lock.
2. Mask off unrelated flags and reject a valid, clean buffer.
3. Reject a nonzero device if the second disk is absent. Otherwise accept the request.
