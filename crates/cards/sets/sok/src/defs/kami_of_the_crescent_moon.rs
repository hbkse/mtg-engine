use crate::ids::KAMI_OF_THE_CRESCENT_MOON;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::turn::Step;

// Kami of the Crescent Moon: At the beginning of each player's draw step, that player draws an additional card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAMI_OF_THE_CRESCENT_MOON,
        "Kami of the Crescent Moon",
        "{U}{U}",
        &["Spirit"],
        1,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Draw, Who::Any),
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Triggering,
                count: Amount::Fixed(1),
            },
        )
        .with_text(
            "At the beginning of each player's draw step, that player draws an additional card.",
        ),
    )
}
