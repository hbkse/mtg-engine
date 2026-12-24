use crate::helpers::*;
use crate::ids::BARBED_SPIKE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Barbed Spike: When this Equipment enters, create a 1/1 colorless Thopter artifact creature token with flying, then attach this Equipment to it.
// Equipped creature gets +1/+0.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(BARBED_SPIKE, "Barbed Spike", "{1}{W}", "{2}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::create_tokens(token("mh2", token_ids::THOPTER_1_1_COLORLESS), 1)
                    .named("created"),
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::named("created"),
                },
            ]))
            .with_text("When this Equipment enters, create a 1/1 colorless Thopter artifact creature token with flying, then attach this Equipment to it."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
}
