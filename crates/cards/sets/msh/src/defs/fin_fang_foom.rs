use crate::helpers::*;
use crate::ids::FIN_FANG_FOOM;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Fin Fang Foom: Flying
// Whenever you cast an instant or sorcery spell that targets an artifact or land, copy that spell. You may choose new targets for the copy. Put two +1/+1 counters on Fin Fang Foom.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIN_FANG_FOOM,
        "Fin Fang Foom",
        "{2}{R}{R}",
        &["Alien", "Dragon", "Villain"],
        3,
        5,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(
                instant_or_sorcery_spell()
                    .targeting(ObjectFilter::permanent().any_type(&[Artifact, Land])),
            ),
            vec![],
            Effect::seq(vec![
                Effect::copy_spell(Objects::Triggering),
                Effect::plus_one_counters_on_self(2),
            ]),
        )
        .with_text("Whenever you cast an instant or sorcery spell that targets an artifact or land, copy that spell. You may choose new targets for the copy. Put two +1/+1 counters on Fin Fang Foom."),
    )
}
