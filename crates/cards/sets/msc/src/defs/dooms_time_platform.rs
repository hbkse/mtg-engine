use crate::ids::DOOMS_TIME_PLATFORM;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Doom's Time Platform: Whenever you attack, exile target nonland card from your graveyard with two time counters on it. If it doesn't have suspend, it gains suspend. (At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost. If it's a creature, it has haste.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DOOMS_TIME_PLATFORM, "Doom's Time Platform", "{4}").with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .not_type(CardType::Land),
            )],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                Effect::PutCounters {
                    on: Objects::named("exiled"),
                    counter: CounterKind::time(),
                    count: Amount::Fixed(2),
                },
                Effect::gain_suspend(Objects::named("exiled")),
            ]),
        )
        .with_text("Whenever you attack, exile target nonland card from your graveyard with two time counters on it. If it doesn't have suspend, it gains suspend."),
    )
}
