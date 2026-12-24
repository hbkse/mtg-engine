use crate::helpers::{cost, instant_or_sorcery_in_your_graveyard};
use crate::ids::BLOODTHIRSTY_ADVERSARY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Bloodthirsty Adversary: Haste
// When this creature enters, you may pay {2}{R} any number of times. When you pay this cost one or more times, put that many +1/+1 counters on this creature, then exile up to that many target instant and/or sorcery cards with mana value 3 or less from your graveyard and copy them. You may cast any number of the copies without paying their mana costs.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BLOODTHIRSTY_ADVERSARY, "Bloodthirsty Adversary", "{1}{R}", &["Vampire"], 2, 2)
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::ManaAnyNumberOfTimes(cost("{2}{R}")),
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard().max_mana_value(3)).up_to(Amount::X)],
                    effect: Box::new(Effect::seq(vec![
                        Effect::PutCounters {
                            on: Objects::This,
                            counter: CounterKind::PlusOnePlusOne,
                            count: Amount::X,
                        },
                        Effect::exile(Objects::EachTarget).named("exiled"),
                        Effect::cast_copies_free(Objects::named("exiled"), u32::MAX),
                    ])),
                })),
                otherwise: None,
            },
        )
        .with_text("When this creature enters, you may pay {2}{R} any number of times. When you pay this cost one or more times, put that many +1/+1 counters on this creature, then exile up to that many target instant and/or sorcery cards with mana value 3 or less from your graveyard and copy them. You may cast any number of the copies without paying their mana costs."),
    )
}
