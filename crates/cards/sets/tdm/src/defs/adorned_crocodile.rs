use crate::helpers::*;
use crate::ids::ADORNED_CROCODILE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Adorned Crocodile: When this creature dies, create a 2/2 black Zombie Druid creature token.
// Renew — {B}, Exile this card from your graveyard: Put a +1/+1 counter on target creature. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ADORNED_CROCODILE, "Adorned Crocodile", "{4}{B}", &["Crocodile"], 5, 3)
        .with_ability(
            Ability::when_dies(Effect::create_tokens(token("tdm", token_ids::ZOMBIE_DRUID), 1))
                .with_text("When this creature dies, create a 2/2 black Zombie Druid creature token."),
        )
        .with_ability(renew(
            "{B}",
            vec![TargetSpec::creature()],
            plus_one_counter_on(Objects::Target(0)),
            "Renew — {B}, Exile this card from your graveyard: Put a +1/+1 counter on target creature. Activate only as a sorcery.",
        ))
}
