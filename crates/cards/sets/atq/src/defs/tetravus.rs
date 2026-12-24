use crate::ids::TETRAVUS;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Tetravus: Flying
// This creature enters with three +1/+1 counters on it.
// At the beginning of your upkeep, you may remove any number of +1/+1 counters from this creature. If you do, create that many 1/1 colorless Tetravite artifact creature tokens. They each have flying and "This token can't be enchanted."
// At the beginning of your upkeep, you may exile any number of tokens created with this creature. If you do, put that many +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    // No Scryfall token set prints the Tetravite: defined here. Rule 303.4c:
    // "can't be enchanted" by any Aura.
    let tetravite = CardDefinition::creature_token("Tetravite", &[], &["Tetravite"], 1, 1)
        .also_type(Artifact)
        .with_keywords(&[Flying])
        .with_ability(Ability::Static(StaticAbility::CantBeEnchanted {
            filter: ObjectFilter::attached_self(),
            by: ObjectFilter::in_zone(FilterZone::Any),
            keeps_attached: false,
        }));
    let this = || Objects::Matching(ObjectFilter::attached_self());
    CardDefinition::creature(TETRAVUS, "Tetravus", "{6}", &["Construct"], 1, 1)
        .also_type(Artifact)
        .with_keywords(&[Flying])
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(3),
            condition: None,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    // Rule 608.2d: how many (none is not doing it), chosen as
                    // it resolves; "that many" is how many were removed.
                    Effect::ChooseNumber {
                        min: 0,
                        max: Some(Amount::Quantity {
                            of: this(),
                            what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                        }),
                    },
                    Effect::RemoveCounters {
                        from: this(),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::ChosenNumber,
                    }.named("counters"),
                    Effect::CreateTokens {
                        player: PlayerRef::Controller,
                        token: Box::new(tetravite),
                        count: Amount::named("counters"),
                        tapped: false,
                        counters: vec![],
                        attached_to: None,
                    }.named("created"),
                    // Rule 607.2c: created with this creature.
                    Effect::Link(Objects::named("created")),
                ]),
            )
            .with_text("At the beginning of your upkeep, you may remove any number of +1/+1 counters from this creature. If you do, create that many 1/1 colorless Tetravite artifact creature tokens. They each have flying and \"This token can't be enchanted.\""),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::permanent().token(true).linked_to_source(),
                        count: Amount::Fixed(i32::MAX),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }.named("chosen"),
                    Effect::exile(Objects::named("chosen")).named("exiled"),
                    Effect::PutCounters {
                        on: this(),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::named("exiled"),
                    },
                ]),
            )
            .with_text("At the beginning of your upkeep, you may exile any number of tokens created with this creature. If you do, put that many +1/+1 counters on this creature."),
        )
}
