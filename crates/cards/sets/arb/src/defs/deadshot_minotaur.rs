use crate::ids::DEADSHOT_MINOTAUR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Deadshot Minotaur: When this creature enters, it deals 3 damage to target creature with flying.
// Cycling {R/G} ({R/G}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEADSHOT_MINOTAUR,
        "Deadshot Minotaur",
        "{3}{R}{G}",
        &["Minotaur"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
            )],
            Effect::damage(3, 0),
        )
        .with_text("When this creature enters, it deals 3 damage to target creature with flying."),
    )
    .with_ability(Ability::cycling("{R/G}"))
}
