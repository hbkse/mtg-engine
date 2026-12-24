use crate::helpers::*;
use crate::ids::THE_ELEVENTH_DOCTOR;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Eleventh Doctor: I. AM. TALKING! — Whenever The Eleventh Doctor deals combat damage to a player, you may exile a card from your hand with a number of time counters on it equal to its mana value. If it doesn't have suspend, it gains suspend.
// {2}: Target creature with power 3 or less can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THE_ELEVENTH_DOCTOR, "The Eleventh Doctor", "{1}{W}{U}", &["Time Lord", "Doctor"], 3, 2)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::card_in_hand().you_control(),
                        count: Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }
                    .named("chosen"),
                    Effect::exile(Objects::named("chosen")).named("exiled"),
                    Effect::PutCounters {
                        on: Objects::named("exiled"),
                        counter: CounterKind::time(),
                        count: Amount::Quantity {
                            of: Objects::named("exiled"),
                            what: Quantity::ManaValue,
                        },
                    },
                    Effect::gain_suspend(Objects::named("exiled")),
                ]),
            )
            .with_text("I. AM. TALKING! — Whenever The Eleventh Doctor deals combat damage to a player, you may exile a card from your hand with a number of time counters on it equal to its mana value. If it doesn't have suspend, it gains suspend."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}")],
                vec![TargetSpec::object(ObjectFilter::creature().max_power(3))],
                Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
            )
            .with_text("{2}: Target creature with power 3 or less can't be blocked this turn."),
        )
}
