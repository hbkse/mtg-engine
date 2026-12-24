use crate::ids::HELLFIRE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Hellfire: Destroy all nonblack creatures. Hellfire deals X plus 3 damage to you, where X is the number of creatures that died this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HELLFIRE, "Hellfire", "{2}{B}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Destroy(Objects::Matching(
                ObjectFilter::creature().not_color(Color::Black),
            )),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Controller),
                amount: Amount::Plus(
                    Box::new(Amount::CountEvents {
                        event: EventFilter::dies(ObjectFilter::creature()),
                        window: Window::ThisResolution,
                    }),
                    3,
                ),
            },
        ]),
    )
}
