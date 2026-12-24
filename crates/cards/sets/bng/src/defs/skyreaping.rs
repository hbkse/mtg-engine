use crate::ids::SKYREAPING;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Skyreaping: Skyreaping deals damage to each creature with flying equal to your devotion to green. (Each {G} in the mana costs of permanents you control counts toward your devotion to green.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SKYREAPING, "Skyreaping", "{1}{G}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature().with_keyword(Keyword::Flying)),
            amount: Amount::Devotion(vec![Color::Green]),
        },
    )
}
