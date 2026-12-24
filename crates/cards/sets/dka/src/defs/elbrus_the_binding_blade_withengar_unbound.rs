use crate::helpers::*;
use crate::ids::ELBRUS_THE_BINDING_BLADE_WITHENGAR_UNBOUND;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Elbrus, the Binding Blade: Equipped creature gets +1/+0.
// When equipped creature deals combat damage to a player, unattach Elbrus, then transform it.
// Equip {1}
// // Withengar Unbound: Flying, intimidate, trample (A creature with intimidate can't be blocked except by artifact creatures and/or creatures that share a color with it.)
// Whenever a player loses the game, put thirteen +1/+1 counters on Withengar Unbound.
pub fn card() -> CardDefinition {
    let id = ELBRUS_THE_BINDING_BLADE_WITHENGAR_UNBOUND;
    CardDefinition::equipment(id.clone(), "Elbrus, the Binding Blade", "{7}", "{1}")
        .legendary()
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::seq(vec![
                    Effect::Unattach(Objects::This),
                    Effect::Transform(Objects::This),
                ]),
            )
            .with_text("When equipped creature deals combat damage to a player, unattach Elbrus, then transform it."),
        )
        .with_back_face(
            CardDefinition::creature(id, "Withengar Unbound", "", &["Demon"], 13, 13)
                .legendary()
                .with_color_indicator(&[Color::Black])
                .with_keywords(&[Keyword::Flying, Keyword::Intimidate, Keyword::Trample])
                .with_ability(
                    Ability::triggered(
                        // Rule 104.3 (`GameEvent::PlayerLost`).
                        Trigger::On(EventFilter::new(EventKind::PlayerLost)),
                        vec![],
                        put_counters(Objects::This, CounterKind::PlusOnePlusOne, 13),
                    )
                    .with_text("Whenever a player loses the game, put thirteen +1/+1 counters on Withengar Unbound."),
                ),
        )
}
