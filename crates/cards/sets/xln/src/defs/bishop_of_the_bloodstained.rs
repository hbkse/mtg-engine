use crate::helpers::*;
use crate::ids::BISHOP_OF_THE_BLOODSTAINED;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bishop of the Bloodstained: When this creature enters, target opponent loses 1 life for each Vampire you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BISHOP_OF_THE_BLOODSTAINED,
        "Bishop of the Bloodstained",
        "{3}{B}{B}",
        &["Vampire", "Cleric"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: count(ObjectFilter::permanent().subtype("Vampire").you_control()),
            },
        )
        .with_text(
            "When this creature enters, target opponent loses 1 life for each Vampire you control.",
        ),
    )
}
