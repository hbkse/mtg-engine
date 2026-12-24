use crate::ids::ZIATORAS_ENVOY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate};

// Ziatora's Envoy: Trample
// Whenever this creature deals combat damage to a player, look at the top card of your library. You may play a land from the top of your library or cast a spell with mana value less than or equal to the damage dealt from the top of your library without paying its mana cost. If you don't, put that card into your hand.
// Blitz {2}{B}{R}{G} (If you cast this spell for its blitz cost, it gains haste and "When this creature dies, draw a card." Sacrifice it at the beginning of the next end step.)
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(
        ZIATORAS_ENVOY,
        "Ziatora's Envoy",
        "{1}{B}{R}{G}",
        &["Lizard", "Warrior"],
        5,
        4,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                Effect::LookAt {
                    what: top(),
                    player: PlayerRef::Controller,
                },
                // Rule 305.1: a land is played (as the land play); anything
                // else is cast (601.2b-c: its mana value judged as it's
                // proposed, against the damage dealt, 608.2h).
                Effect::if_else(
                    Condition::Matches {
                        what: top(),
                        filter: ObjectFilter::in_zone(FilterZone::Library)
                            .with(Predicate::Type(vec![CardType::Land])),
                    },
                    Effect::Optional {
                        effect: Box::new(Effect::PlayLand(top())),
                    },
                    Effect::CastIfAble {
less: 0,
                        what: top(),
                        player: PlayerRef::Controller,
                        free: true,
                        optional: true,
                        exiled_instead_of_graveyard: false,
                        cost: None,
                        any_mana: false,
                        transformed: false,
                        face_down: false,
                        spell_max_mana_value: Some(Amount::EventAmount),
                        spells: None,
                    },
                ).named("cast"),
                // "If you don't": nothing was played or cast (the card is
                // still on top).
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::named("cast"),
                        n: 0,
                    },
                    Effect::ReturnToHand(top()),
                ),
            ]),
        )
        .with_text("Whenever this creature deals combat damage to a player, look at the top card of your library. You may play a land from the top of your library or cast a spell with mana value less than or equal to the damage dealt from the top of your library without paying its mana cost. If you don't, put that card into your hand."),
    )
    .blitz("{2}{B}{R}{G}")
}
