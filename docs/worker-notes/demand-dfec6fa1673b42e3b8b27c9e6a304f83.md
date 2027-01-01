I will compare fraction's wide arithmetic needs with the existing private Blood module and native tests.
I will reuse sufficient implementation and add only missing arithmetic or boundary coverage.
I will run focused offline native checks, preserving fixtures, APIs, the plan and the Blood gate step.
The whole gate is reserved for merge checks by the session instructions.
Initial inspection found no wide module; native boundary tests now specify the missing private operations.
Added private two-word magnitudes and four-word intermediates; multiplication and division follow src/fraction.rs operation order.
