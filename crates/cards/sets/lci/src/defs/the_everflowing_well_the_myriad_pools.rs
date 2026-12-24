use crate::helpers::*;
use crate::ids::THE_EVERFLOWING_WELL_THE_MYRIAD_POOLS;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// The Everflowing Well: When The Everflowing Well enters, mill two cards, then draw two cards.
// Descend 8 — At the beginning of your upkeep, if there are eight or more permanent cards in your graveyard, transform The Everflowing Well.
// // The Myriad Pools: (Transforms from The Everflowing Well.)
// {T}: Add {U}.
// Whenever you cast a permanent spell using mana produced by The Myriad Pools, up to one other target permanent you control becomes a copy of that spell until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        THE_EVERFLOWING_WELL_THE_MYRIAD_POOLS,
        "The Everflowing Well",
        "{2}{U}",
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(2),
            },
            Effect::draw(2),
        ]))
        .with_text("When The Everflowing Well enters, mill two cards, then draw two cards."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_upkeep(),
            Condition::AmountAtLeast {
                amount: count(permanent_card(FilterZone::Graveyard).you_control()),
                n: 8,
            },
            vec![],
            Effect::Transform(Objects::This),
        )
        .with_text("Descend 8 — At the beginning of your upkeep, if there are eight or more permanent cards in your graveyard, transform The Everflowing Well."),
    )
    .with_back_face(
        CardDefinition::land(THE_EVERFLOWING_WELL_THE_MYRIAD_POOLS, "The Myriad Pools")
            .also_type(CardType::Artifact)
            .legendary()
            .with_ability(Ability::tap_for_mana(ManaType::Blue))
            .with_ability(
                Ability::triggered_if(
                    Trigger::you_cast(ObjectFilter::spell().any_type(&[
                        CardType::Artifact,
                        CardType::Creature,
                        CardType::Enchantment,
                        CardType::Planeswalker,
                        CardType::Battle,
                    ])),
                    Condition::AmountAtLeast {
                        amount: Amount::Quantity {
                            of: Objects::Triggering,
                            what: Quantity::ManaFromSourcesSpentToCast(
                                ObjectFilter::attached_self(),
                            ),
                        },
                        n: 1,
                    },
                    vec![TargetSpec::object(ObjectFilter::permanent().you_control().other()).optional()],
                    Effect::BecomeCopy {
                        what: Objects::Target(0),
                        of: Objects::Triggering,
                        except: CopyExceptions::default(),
                        keep_this_ability: false,
                        until_end_of_turn: true,
                    },
                )
                .with_text("Whenever you cast a permanent spell using mana produced by The Myriad Pools, up to one other target permanent you control becomes a copy of that spell until end of turn."),
            ),
    )
}
