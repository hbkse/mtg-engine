use crate::helpers::*;
use crate::ids::HELMUT_ZEMO_MASTERMIND;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Helmut Zemo, Mastermind: Whenever Helmut Zemo attacks, you may cast target instant or sorcery card with mana value less than or equal to his power from your graveyard. If that spell would be put into your graveyard, exile it instead. If you cast a spell this way, put a +1/+1 counter on Helmut Zemo.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HELMUT_ZEMO_MASTERMIND, "Helmut Zemo, Mastermind", "{2}{U}", &["Human", "Noble", "Villain"], 2, 2)
.legendary()
.with_ability(Ability::triggered(
    Trigger::this_attacks(),
    vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard().max_mana_value_amount(Amount::Quantity { of: Objects::This, what: Quantity::Power }))],
    Effect::seq(vec![
        // Its costs are paid as usual.
        Effect::may_cast(Objects::Target(0), false).exiled_instead_of_graveyard().named("cast"),
        Effect::when(
            Condition::AmountAtLeast { amount: Amount::named("cast"), n: 1 },
            Effect::plus_one_counters_on_self(1),
        ),
    ]),
).with_text("Whenever Helmut Zemo attacks, you may cast target instant or sorcery card with mana value less than or equal to his power from your graveyard. If that spell would be put into your graveyard, exile it instead. If you cast a spell this way, put a +1/+1 counter on Helmut Zemo."))
}
