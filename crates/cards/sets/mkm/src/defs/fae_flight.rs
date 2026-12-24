use crate::ids::FAE_FLIGHT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Fae Flight: Flash
// Enchant creature
// When this Aura enters, enchanted creature gains hexproof until end of turn.
// Enchanted creature gets +1/+0 and has flying.
pub fn card() -> CardDefinition {
    CardDefinition::aura(FAE_FLIGHT, "Fae Flight", "{1}{U}", ObjectFilter::creature())
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::gain_keyword(Objects::Attached, Keyword::Hexproof),
            )
            .with_text(
                "When this Aura enters, enchanted creature gains hexproof until end of turn.",
            ),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
}
