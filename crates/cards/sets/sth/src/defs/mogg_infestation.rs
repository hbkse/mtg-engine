use crate::ids::MOGG_INFESTATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mogg Infestation: Destroy all creatures target player controls. For each creature that died this way, that player creates two 1/1 red Goblin creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MOGG_INFESTATION, "Mogg Infestation", "{3}{R}{R}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Matching(
                ObjectFilter::creature().controlled_by_target(0),
            )),
            Effect::create_tokens_for(
                PlayerRef::Target(0),
                CardDefinition::creature_token("Goblin", &[Color::Red], &["Goblin"], 1, 1),
                Amount::Scaled(
                    Box::new(Amount::CountEvents {
                        event: EventFilter::dies(ObjectFilter::creature()),
                        window: Window::ThisResolution,
                    }),
                    2,
                ),
            ),
        ]),
    )
}
