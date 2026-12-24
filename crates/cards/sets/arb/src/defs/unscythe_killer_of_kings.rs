use crate::helpers::*;
use crate::ids::UNSCYTHE_KILLER_OF_KINGS;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::event::EventKind;
use mtg_engine_core::event::Window;
use mtg_engine_core::target::*;

// Unscythe, Killer of Kings: Equipped creature gets +3/+3 and has first strike.
// Whenever a creature dealt damage by equipped creature this turn dies, you may exile that card. If you do, create a 2/2 black Zombie creature token.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(UNSCYTHE_KILLER_OF_KINGS, "Unscythe, Killer of Kings", "{U}{B}{B}{R}", "{2}")
        .legendary()
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::FirstStrike))
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature().events_this_turn(
                    EventFilter::new(EventKind::DamageDealt).source(ObjectFilter::attached()),
                    EventRole::Object,
                )),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::exile(Objects::Triggering),
                        Effect::when(
                            Condition::Happened {
                                event: EventFilter::new(EventKind::ZoneChange)
                                    .from(FilterZone::Graveyard)
                                    .to(FilterZone::Exile),
                                window: Window::ThisResolution,
                            },
                            Effect::create_tokens(token("arb", token_ids::ZOMBIE_2_2_BLACK), 1),
                        ),
                    ])),
                },
            )
            .with_text("Whenever a creature dealt damage by equipped creature this turn dies, you may exile that card. If you do, create a 2/2 black Zombie creature token."),
        )
}
