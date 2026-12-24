use crate::helpers::*;
use crate::ids::RECON_CRAFT_THETA;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;

// Recon Craft Theta: Flying
// When this Vehicle enters, create a 0/0 blue Alien creature token. Put a +1/+1 counter on it.
// Whenever this Vehicle attacks, proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
// Crew 2
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RECON_CRAFT_THETA, "Recon Craft Theta", "{4}")
.with_subtypes(&["Vehicle"])
.with_pt(4, 4)
.with_keywords(&[Keyword::Flying])
.with_ability(
    Ability::when_enters(Effect::seq(vec![
        Effect::create_tokens(token("pip", token_ids::ALIEN_0_0_BLUE), 1).named("created"),
        plus_one_counter_on(Objects::named("created")),
    ]))
    .with_text("When this Vehicle enters, create a 0/0 blue Alien creature token. Put a +1/+1 counter on it."),
)
.with_ability(Ability::when_attacks(Effect::Proliferate).with_text("Whenever this Vehicle attacks, proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)"))
.with_ability(Ability::crew(2))
}
