use crate::helpers::*;
use crate::ids::BOROS_MASTIFF;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Boros Mastiff: Battalion — Whenever this creature and at least two other creatures attack, this creature gains lifelink until end of turn. (Damage dealt by a creature with lifelink also causes its controller to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(BOROS_MASTIFF, "Boros Mastiff", "{1}{W}", &["Dog"], 2, 2).with_ability(
        Ability::triggered(
            battalion(),
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Lifelink),
        )
        .with_text("Battalion — Whenever this creature and at least two other creatures attack, this creature gains lifelink until end of turn. (Damage dealt by a creature with lifelink also causes its controller to gain that much life.)"),
    )
}
