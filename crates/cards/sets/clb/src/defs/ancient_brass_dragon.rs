use crate::ids::ANCIENT_BRASS_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::{ObjectFilter, TargetSpec, Together};

// Ancient Brass Dragon: Flying
// Whenever this creature deals combat damage to a player, roll a d20. When you do, put any number of target creature cards with total mana value X or less from graveyards onto the battlefield under your control, where X is the result.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ANCIENT_BRASS_DRAGON, "Ancient Brass Dragon", "{5}{B}{B}", &["Elder", "Dragon"], 7, 6)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                // Rule 706.4: a die roll with no results table.
                Effect::roll_die(20, vec![]),
                Effect::call_amount(
                    "result",
                    Amount::SumEvents {
                        event: EventFilter::rolled_dice(Who::You),
                        window: Window::ThisResolution,
                    },
                ),
                // Rule 603.12.
                Effect::ReflexiveTrigger {
                    targets: vec![
                        TargetSpec::object(
                            ObjectFilter::card_in_graveyard()
                                .with_type(CardType::Creature)
                                .for_any_player(),
                        )
                        .any_number()
                        .together(Together::TotalManaValueAtMost(Amount::named("result"))),
                    ],
                    effect: Box::new(Effect::put_onto_battlefield(Objects::EachTarget)),
                },
            ]),
        )
        .with_text("Whenever this creature deals combat damage to a player, roll a d20. When you do, put any number of target creature cards with total mana value X or less from graveyards onto the battlefield under your control, where X is the result."),
    )
}
