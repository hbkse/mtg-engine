use crate::helpers::*;
use crate::ids::CROAKING_COUNTERPART;
use mtg_engine_core::ability::{Ability, CopyExceptions};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Croaking Counterpart: Create a token that's a copy of target non-Frog creature, except it's a 1/1 green Frog.
// Flashback {3}{G}{U} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CROAKING_COUNTERPART, "Croaking Counterpart", "{1}{G}{U}")
        .with_ability(Ability::flashback("{3}{G}{U}"))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().not_subtype("Frog"),
            )],
            token_copy(
                Objects::Target(0),
                CopyExceptions {
                    power_toughness: Some((1, 1)),
                    set_colors: Some(vec![Color::Green]),
                    set_subtypes: Some(vec!["Frog".to_string()]),
                    ..Default::default()
                },
            ),
        )
}
