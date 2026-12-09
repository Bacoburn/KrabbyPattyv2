1. Read the first state and terminate immediately for a killed user process.
2. Read the second state and yield only when a timer interrupted a running process.
3. After that decision always read the state again. Terminate a killed user process.
