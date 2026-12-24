use crate::helpers::*;
use crate::ids::CATHARS_COMPANION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Cathar's Companion: Whenever you cast a noncreature spell, this creature gains indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(CATHARS_COMPANION, "Cathar's Companion", "{2}{W}", &["Dog"], 3, 1)
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, noncreature_spell()),
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Indestructible),
            )
            .with_text("Whenever you cast a noncreature spell, this creature gains indestructible until end of turn."),
        )
}
