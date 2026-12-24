use crate::helpers::*;
use crate::ids::EXTRACTION_SPECIALIST;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects};
use mtg_engine_core::target::TargetSpec;

// Extraction Specialist: Lifelink
// When this creature enters, return target creature card with mana value 2 or less from your graveyard to the battlefield. That creature can't attack or block for as long as you control this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EXTRACTION_SPECIALIST,
        "Extraction Specialist",
        "{2}{W}",
        &["Human", "Rogue"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                creature_card_in_your_graveyard().max_mana_value(2),
            )],
            Effect::seq(vec![
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
                // Rule 611.2b: while you control Extraction Specialist.
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::YouControlSource,
                    effect: Box::new(Effect::restrict(
                        Objects::Target(0),
                        Restriction::CantAttackOrBlock,
                    )),
                },
            ]),
        )
        .with_text("When this creature enters, return target creature card with mana value 2 or less from your graveyard to the battlefield. That creature can't attack or block for as long as you control this creature."),
    )
}
