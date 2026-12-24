use crate::ids::ALCHEMISTS_GIFT;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Alchemist's Gift: Target creature gets +1/+1 and gains your choice of deathtouch or lifelink until end of turn. (Any amount of damage a creature with deathtouch deals to a creature is enough to destroy it. Damage dealt by a creature with lifelink also causes its controller to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(ALCHEMISTS_GIFT, "Alchemist's Gift", "{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 1, 1),
            Effect::ChoiceOf(vec![
                Effect::gain_keyword(Objects::Target(0), Deathtouch),
                Effect::gain_keyword(Objects::Target(0), Lifelink),
            ]),
        ]),
    )
}
