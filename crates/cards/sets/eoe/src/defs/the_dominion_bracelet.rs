use crate::helpers::*;
use crate::ids::THE_DOMINION_BRACELET;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ForAsLongAs, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, Predicate, SourceRelation, TargetSpec};

// The Dominion Bracelet: Equipped creature gets +1/+1 and has "{15}, Exile The Dominion Bracelet: You control target opponent during their next turn. This ability costs {X} less to activate, where X is this creature's power. Activate only as a sorcery." (You see all cards that player could see and make all decisions for them.)
// Equip {1}
pub fn card() -> CardDefinition {
    let control = Ability::Activated(ActivatedAbility {
        costs_less: Some(Amount::Quantity {
            of: Objects::This,
            what: Quantity::Power,
        }),
        ..ActivatedAbility::new(
            vec![
                mana("{15}"),
                Cost::ExileMatching(
                    ObjectFilter::permanent().with(Predicate::Source(SourceRelation::Granter)),
                ),
            ],
            vec![TargetSpec::opponent()],
            Effect::control_player(0, ForAsLongAs::DuringNextTurn(PlayerRef::Target(0))),
        )
    })
    .activate_only_as_sorcery()
    .with_text("{15}, Exile The Dominion Bracelet: You control target opponent during their next turn. This ability costs {X} less to activate, where X is this creature's power. Activate only as a sorcery.");
    CardDefinition::equipment(THE_DOMINION_BRACELET, "The Dominion Bracelet", "{2}", "{1}")
        .legendary()
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(control),
        }))
}
