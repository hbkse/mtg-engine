use crate::helpers::*;
use crate::ids::BITING_PALM_NINJA;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Biting-Palm Ninja: Ninjutsu {2}{B} ({2}{B}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)
// This creature enters with a menace counter on it.
// Whenever this creature deals combat damage to a player, you may remove a menace counter from it. When you do, that player reveals their hand and you choose a nonland card from it. Exile that card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BITING_PALM_NINJA,
        "Biting-Palm Ninja",
        "{2}{B}",
        &["Human", "Ninja"],
        3,
        3,
    )
    .with_ability(Ability::ninjutsu("{2}{B}"))
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: named("menace"),
        count: Amount::Fixed(1),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                Effect::Optional {
                    effect: Box::new(Effect::RemoveCounters {
                        from: Objects::This,
                        counter: CounterKind::Named("menace".into()),
                        count: Amount::Fixed(1),
                    }),
                }.named("counters"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("counters"),
                        n: 1,
                    },
                    Effect::ReflexiveTrigger {
                        targets: vec![],
                        effect: Box::new(Effect::ChooseCards {
                            chooser: PlayerRef::Controller,
                            from: CardSource::HandOf(PlayerRef::Triggering),
                            filter: ObjectFilter::card_in_hand().not_type(CardType::Land),
                            min: 1,
                            max: 1,
                            destination: CardDestination::Exile,
                            rest: RestDestination::Stay,
                            together: vec![],
                        }),
                    },
                ),
            ]),
        )
        .with_text("Whenever this creature deals combat damage to a player, you may remove a menace counter from it. When you do, that player reveals their hand and you choose a nonland card from it. Exile that card."),
    )
}
