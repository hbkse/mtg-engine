use crate::ids::GLAZE_FIEND;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Glaze Fiend: Flying
// Whenever another artifact you control enters, this creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GLAZE_FIEND, "Glaze Fiend", "{1}{B}", &["Illusion"], 0, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::enters(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control()
                        .other(),
                ),
                vec![],
                Effect::Pump {
                    what: mtg_engine_core::effect::Objects::This,
                    power: mtg_engine_core::effect::Amount::Fixed(2),
                    toughness: mtg_engine_core::effect::Amount::Fixed(2),
                },
            )
            .with_text("Whenever another artifact you control enters, this creature gets +2/+2 until end of turn."),
        )
}
