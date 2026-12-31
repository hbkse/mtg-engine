use crate::helpers::*;
use crate::ids::LIKENESS_LOOTER;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::ability::{Ability, CopyExceptions, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Likeness Looter: Flying
// {T}: Draw a card, then discard a card.
// {X}: This creature becomes a copy of target creature card in your graveyard with mana value X, except it has flying and this ability. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIKENESS_LOOTER,
        "Likeness Looter",
        "{U}{B}",
        &["Faerie", "Shapeshifter"],
        1,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::activated(vec![Cost::Tap], vec![], draw_then_discard(1, 1))
            .with_text("{T}: Draw a card, then discard a card."),
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{X}")],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Creature)
                    .mana_value_amount(Amount::X),
            )],
            Effect::BecomeCopy {
                what: Objects::This,
                of: Objects::Target(0),
                except: CopyExceptions {
                    add_abilities: vec![Ability::Keyword(Flying)],
                    ..Default::default()
                },
                keep_this_ability: true,
                until_end_of_turn: false,
            },
        )
        .with_text("{X}: This creature becomes a copy of target creature card in your graveyard with mana value X, except it has flying and this ability. Activate only as a sorcery."),
    )
}
