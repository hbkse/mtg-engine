use crate::helpers::*;
use crate::ids::ARCHENEMYS_CHARM;
use mtg_engine_core::ability::Keyword::Lifelink;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Archenemy's Charm: Choose one —
// • Exile target creature or planeswalker.
// • Return one or two target creature and/or planeswalker cards from your graveyard to your hand.
// • Put two +1/+1 counters on target creature you control. It gains lifelink until end of turn.
pub fn card() -> CardDefinition {
    let card_in_your_graveyard = || {
        TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .you_control()
                .any_type(&[Creature, Planeswalker]),
        )
    };
    CardDefinition::instant(ARCHENEMYS_CHARM, "Archenemy's Charm", "{B}{B}{B}").modal(vec![
        (
            vec![TargetSpec::creature_or_planeswalker()],
            Effect::exile(Objects::Target(0)),
        ),
        (
            vec![
                card_in_your_graveyard(),
                card_in_your_graveyard().optional(),
            ],
            Effect::ReturnToHand(Objects::EachTarget),
        ),
        (
            vec![TargetSpec::object(creatures_you_control())],
            Effect::seq(vec![
                plus_one(Objects::Target(0), 2),
                Effect::gain_keyword(Objects::Target(0), Lifelink),
            ]),
        ),
    ])
}
