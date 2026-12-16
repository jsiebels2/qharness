#[derive(Debug)]
pub struct Gate {
    pub gate: String,
    pub qubits: Vec<usize>,
}

#[derive(Debug)]
pub struct Circuit {
    pub n_qubits: usize,
    gates: Vec<Gate>,
}

impl Circuit {
    pub fn new(qubits: usize) -> Self { Circuit { n_qubits: qubits, gates: Vec::new() } }
    pub fn push(&mut self, g: Gate) { 
        assert!(g.qubits.iter().all(|&q| q < self.n_qubits), "qubit is out of range");
        self.gates.push(g); 
    }
}
