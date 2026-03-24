use mollusk_svm::Mollusk;
use solana_address::Address;
use solana_instruction::{AccountMeta, Instruction};

#[test]
fn test_qsr03_entrypoint_crash() {
    std::env::set_var("SBF_OUT_DIR", "target/deploy");
    let program_id = Address::new_unique();
    let mollusk = Mollusk::new(&program_id, "quasar_poc");

    let instruction = Instruction::new_with_bytes(
        program_id,
        &[0], // Discriminator = 0
        vec![],
    );

    let result = mollusk.process_instruction(&instruction, &vec![]);
    assert!(
        result.program_result.is_err(), 
        "The program should crash instantly due to QSR-03."
    );
    let err_str = format!("{:?}", result.program_result);
    assert!(err_str.contains("Access violation") || err_str.contains("ProgramFailedToComplete") || err_str.contains("Failure"), 
        "Expected Entrypoint Access Violation or Memory Mapping Fault, got: {}", err_str);
}

#[test]
fn test_qsr01_oob_memory_read() {
    std::env::set_var("SBF_OUT_DIR", "target/deploy");
    let program_id = Address::new_unique();
    let mollusk = Mollusk::new(&program_id, "quasar_poc");

    // OOB Bug Setup: We pass ZERO accounts instead of 1.
    let instruction = Instruction::new_with_bytes(
        program_id,
        &[0],
        vec![], 
    );

    let result = mollusk.process_instruction(&instruction, &vec![]);
    assert!(result.program_result.is_err());
}
