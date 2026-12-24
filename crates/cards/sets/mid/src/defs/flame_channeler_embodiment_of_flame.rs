use crate::helpers::*;
use crate::ids::FLAME_CHANNELER_EMBODIMENT_OF_FLAME;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayUntil};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Flame Channeler: When a spell you control deals damage, transform this creature.
// // Embodiment of Flame: Whenever a spell you control deals damage, put a flame counter on this creature.
// {1}, Remove a flame counter from this creature: Exile the top card of your library. You may play that card this turn.
pub fn card() -> CardDefinition {
    let spell_deals_damage = || {
        Trigger::On(
            EventFilter::new(EventKind::SourceDealtDamage)
                .source(ObjectFilter::spell().you_control()),
        )
    };
    CardDefinition::creature(
        FLAME_CHANNELER_EMBODIMENT_OF_FLAME,
        "Flame Channeler",
        "{1}{R}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            spell_deals_damage(),
            vec![],
            Effect::Transform(Objects::This),
        )
        .with_text("When a spell you control deals damage, transform this creature."),
    )
    .with_back_face(
        CardDefinition::creature(
            FLAME_CHANNELER_EMBODIMENT_OF_FLAME,
            "Embodiment of Flame",
            "",
            &["Elemental", "Wizard"],
            3,
            3,
        )
        .with_color_indicator(&[Color::Red])
        .with_ability(
            Ability::triggered(
                spell_deals_damage(),
                vec![],
                put_counters(Objects::This, named("flame"), 1),
            )
            .with_text("Whenever a spell you control deals damage, put a flame counter on this creature."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::RemoveCounters {
                        counter: named("flame"),
                        count: 1,
                    },
                ],
                vec![],
                may_play_top(1, None, PlayUntil::EndOfTurn),
            )
            .with_text("{1}, Remove a flame counter from this creature: Exile the top card of your library. You may play that card this turn."),
        ),
    )
}
