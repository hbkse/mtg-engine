use crate::helpers::*;
use crate::ids::WARREN_WEIRDING;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::*;

// Warren Weirding: Target player sacrifices a creature of their choice. If a Goblin is sacrificed this way, that player creates two 1/1 black Goblin Rogue creature tokens, and those tokens gain haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WARREN_WEIRDING, "Warren Weirding", "{1}{B}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Goblin"])
        .spell(
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::PlayerSacrifices {
                    player: PlayerRef::Target(0),
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(1),
                },
                // "Sacrificed this way": judged as it last existed (603.10a).
                Effect::when(
                    Condition::Happened {
                        event: EventFilter::new(EventKind::Sacrificed)
                            .object(ObjectFilter::in_zone(FilterZone::Any).subtype("Goblin")),
                        window: Window::ThisResolution,
                    },
                    Effect::seq(vec![
                        // That player creates them; the tokens gain haste.
                        Effect::create_tokens_for(
                            PlayerRef::Target(0),
                            token("mor", token_ids::GOBLIN_ROGUE),
                            Amount::Fixed(2),
                        )
                        .named("created"),
                        Effect::gain_keyword(Objects::named("created"), Keyword::Haste),
                    ]),
                ),
            ]),
        )
}
