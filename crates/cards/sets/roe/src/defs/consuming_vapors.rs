use crate::ids::CONSUMING_VAPORS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::event::EventKind;
use mtg_engine_core::event::Window;
use mtg_engine_core::target::*;

// Consuming Vapors: Target player sacrifices a creature of their choice. You gain life equal to that creature's toughness.
// Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of your next upkeep, you may cast this card from exile without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CONSUMING_VAPORS, "Consuming Vapors", "{3}{B}")
        .with_keywords(&[Keyword::Rebound])
        .spell(
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::PlayerSacrifices {
                    player: PlayerRef::Target(0),
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(1),
                }
                .named("sacrificed"),
                // Ruling: only if a creature was sacrificed, with its toughness
                // as it last existed on the battlefield.
                Effect::when(
                    Condition::Happened {
                        event: EventFilter::new(EventKind::Sacrificed),
                        window: Window::ThisResolution,
                    },
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: Amount::Quantity {
                            of: Objects::named("sacrificed"),
                            what: Quantity::Toughness,
                        },
                    },
                ),
            ]),
        )
}
