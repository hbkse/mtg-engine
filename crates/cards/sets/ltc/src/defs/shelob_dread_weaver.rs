use crate::helpers::*;
use crate::ids::SHELOB_DREAD_WEAVER;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shelob, Dread Weaver: Whenever a nontoken creature an opponent controls dies, exile it.
// {2}{B}, Put a creature card exiled with Shelob into its owner's graveyard: Put two +1/+1 counters on Shelob. Draw a card.
// {X}{1}{B}: Put target creature card with mana value X exiled with Shelob onto the battlefield tapped under your control.
pub fn card() -> CardDefinition {
    let exiled = || {
        ObjectFilter::card_in_exile()
            .with_type(CardType::Creature)
            .exiled_with_source()
    };
    CardDefinition::creature(SHELOB_DREAD_WEAVER, "Shelob, Dread Weaver", "{3}{B}", &["Spider", "Demon"], 3, 3)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::dies(opponents_creature().token(false)),
                vec![],
                Effect::ExileWithSource(Objects::Triggering),
            )
            .with_text("Whenever a nontoken creature an opponent controls dies, exile it."),
        )
        // Rule 607.2a: both linked to the ability above.
        .with_ability(
            Ability::activated(
                vec![mana("{2}{B}"), Cost::put_into_graveyard(exiled(), 1)],
                vec![],
                Effect::seq(vec![
                    put_counters(Objects::This, CounterKind::PlusOnePlusOne, 2),
                    Effect::draw(1),
                ]),
            )
            .with_text("{2}{B}, Put a creature card exiled with Shelob into its owner's graveyard: Put two +1/+1 counters on Shelob. Draw a card."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{X}{1}{B}")],
                vec![TargetSpec::object(exiled().mana_value_amount(Amount::X))],
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: true,
                    counters: vec![],
                },
            )
            .with_text("{X}{1}{B}: Put target creature card with mana value X exiled with Shelob onto the battlefield tapped under your control."),
        )
}
