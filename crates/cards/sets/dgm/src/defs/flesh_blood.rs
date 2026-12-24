use crate::helpers::*;
use crate::ids::FLESH_BLOOD;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Flesh // Blood
// Flesh ({3}{B}{G}, Sorcery): Exile target creature card from a graveyard. Put X +1/+1 counters on target creature, where X is the power of the card you exiled.
// Blood ({R}{G}, Sorcery): Target creature you control deals damage equal to its power to any target.
// Fuse (You may cast one or both halves of this card from your hand.)
pub fn card() -> CardDefinition {
    let id = FLESH_BLOOD;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::sorcery(id.clone(), "Flesh", "{3}{B}{G}").spell(
            vec![
                TargetSpec::object(ObjectFilter::card_in_graveyard().with_type(CardType::Creature)),
                TargetSpec::creature().separate_word(),
            ],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                Effect::PutCounters {
                    on: Objects::Target(1),
                    counter: CounterKind::PlusOnePlusOne,
                    // Rule 608.2h: the power of the card as it last existed in
                    // the graveyard.
                    count: Amount::Quantity {
                        of: Objects::named("exiled"),
                        what: Quantity::Power,
                    },
                },
            ]),
        ),
        CardDefinition::sorcery(id, "Blood", "{R}{G}")
            .spell(
                vec![
                    TargetSpec::creature().you_control(),
                    TargetSpec::any_target().separate_word(),
                ],
                deals_its(0, 1, Quantity::Power),
            )
            .with_keywords(&[Keyword::Fuse]),
    )
}
