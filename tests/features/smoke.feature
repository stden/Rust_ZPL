Feature: Rust ZPL smoke test
  Verify the ZPL parser and renderer types are available

  Scenario: Core library module is accessible
    Given the application is built
    Then the core types should be defined
