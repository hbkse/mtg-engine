use crate::helpers::*;
use crate::ids::DONAL_HERALD_OF_WINGS;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Donal, Herald of Wings: Whenever you cast a nonlegendary creature spell with flying, you may copy it, except the copy is a 1/1 Spirit in addition to its other types. Do this only once each turn. (The copy becomes a token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DONAL_HERALD_OF_WINGS,
        "Donal, Herald of Wings",
        "{2}{U}{U}",
        &["Human", "Wizard"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(
                ObjectFilter::spell()
                    .with_type(CardType::Creature)
                    .not_supertype(Supertype::Legendary)
                    .with_keyword(Keyword::Flying),
            ),
            vec![],
            // Rule 603.2h: "do this only once each turn".
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::DoneOnceThisTurn,
                    Effect::copy_spell_same_targets(Objects::Triggering).copy_except(
                        CopyExceptions {
                            power_toughness: Some((1, 1)),
                            add_subtypes: strings(&["Spirit"]),
                            ..Default::default()
                        },
                    ),
                ])),
            },
        )
        .do_only_once_each_turn()
        .with_text("Whenever you cast a nonlegendary creature spell with flying, you may copy it, except the copy is a 1/1 Spirit in addition to its other types. Do this only once each turn. (The copy becomes a token.)"),
    )
}
