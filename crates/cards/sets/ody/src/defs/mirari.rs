use crate::helpers::*;
use crate::ids::MIRARI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Mirari: Whenever you cast an instant or sorcery spell, you may pay {3}. If you do, copy that spell. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MIRARI, "Mirari", "{5}")
        .legendary()
        .with_ability(
            Ability::triggered(
                you_cast_instant_or_sorcery(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{3}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::copy_spell(Objects::Triggering))),
                    otherwise: None,
                },
            )
            .with_text("Whenever you cast an instant or sorcery spell, you may pay {3}. If you do, copy that spell. You may choose new targets for the copy."),
        )
}
