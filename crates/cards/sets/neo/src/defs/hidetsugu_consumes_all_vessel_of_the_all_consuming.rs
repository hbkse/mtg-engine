use crate::helpers::*;
use crate::ids::HIDETSUGU_CONSUMES_ALL_VESSEL_OF_THE_ALL_CONSUMING;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Hidetsugu Consumes All: (As this Saga enters and after your draw step, add a lore counter.)
// I — Destroy each nonland permanent with mana value 1 or less.
// II — Exile all graveyards.
// III — Exile this Saga, then return it to the battlefield transformed under your control.
// // Vessel of the All-Consuming: Trample
// Whenever this creature deals damage, put a +1/+1 counter on it.
// Whenever this creature deals damage to a player, if it has dealt 10 or more damage to that player this turn, they lose the game.
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        HIDETSUGU_CONSUMES_ALL_VESSEL_OF_THE_ALL_CONSUMING,
        "Hidetsugu Consumes All",
        "{1}{B}{R}",
    )
    .with_ability(
        Ability::chapter(
            &[1],
            vec![],
            Effect::Destroy(Objects::Matching(nonland_permanent().max_mana_value(1))),
        )
        .with_text("I — Destroy each nonland permanent with mana value 1 or less."),
    )
    .with_ability(
        Ability::chapter(
            &[2],
            vec![],
            Effect::exile(Objects::Matching(ObjectFilter::card_in_graveyard())),
        )
        .with_text("II — Exile all graveyards."),
    )
    .with_ability(
        // Rule 712.11a: it returns with its back face up.
        Ability::chapter(
            &[3],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::This).named("exiled"),
                Effect::PutOntoBattlefieldTransformed(Objects::named("exiled")),
            ]),
        )
        .with_text("III — Exile this Saga, then return it to the battlefield transformed under your control."),
    )
    .with_back_face(
        CardDefinition::creature(
            HIDETSUGU_CONSUMES_ALL_VESSEL_OF_THE_ALL_CONSUMING,
            "Vessel of the All-Consuming",
            "",
            &["Ogre", "Shaman"],
            3,
            3,
        )
        .also_type(CardType::Enchantment)
        .with_color_indicator(&[Color::Black, Color::Red])
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached_self(),
                    None,
                    DamageRecipient::Anything,
                ),
                vec![],
                put_counters(Objects::This, CounterKind::PlusOnePlusOne, 1),
            )
            .with_text("Whenever this creature deals damage, put a +1/+1 counter on it."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::deals_damage(
                    ObjectFilter::attached_self(),
                    None,
                    DamageRecipient::Player(mtg_engine_core::ability::Who::Any),
                ),
                Condition::AmountAtLeast {
                    amount: Amount::SumEvents {
                        event: EventFilter::new(EventKind::DamageDealt)
                            .source(ObjectFilter::attached_self())
                            .with(EventPredicate::PlayerIs(PlayerRef::Triggering)),
                        window: Window::ThisTurn,
                    },
                    n: 10,
                },
                vec![],
                Effect::LoseGame {
                    player: PlayerRef::Triggering,
                },
            )
            .with_text("Whenever this creature deals damage to a player, if it has dealt 10 or more damage to that player this turn, they lose the game."),
        ),
    )
}
