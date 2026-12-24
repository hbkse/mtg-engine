use crate::ids::DAXOS_OF_MELETIS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Daxos of Meletis: Daxos can't be blocked by creatures with power 3 or greater.
// Whenever Daxos deals combat damage to a player, exile the top card of that player's library. You gain life equal to that card's mana value. Until end of turn, you may cast that card and you may spend mana as though it were mana of any color to cast that spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAXOS_OF_MELETIS,
        "Daxos of Meletis",
        "{1}{W}{U}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().min_power(3)),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::DefendingPlayer,
                    count: Box::new(Amount::Fixed(1)),
                }).named("exiled"),
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::named("exiled"),
                        what: Quantity::ManaValue,
                    },
                },
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: true,
                    terms: PlayTerms {
                        any_color: true,
                        ..Default::default()
                    },
                },
            ]),
        )
        .with_text("Whenever Daxos deals combat damage to a player, exile the top card of that player's library. You gain life equal to that card's mana value. Until end of turn, you may cast that card and you may spend mana as though it were mana of any color to cast that spell."),
    )
}
