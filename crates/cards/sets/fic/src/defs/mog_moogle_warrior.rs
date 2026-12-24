use crate::helpers::*;
use crate::ids::MOG_MOOGLE_WARRIOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Mog, Moogle Warrior: Lifelink
// Dance — At the beginning of your end step, each player may discard a card. Each player who discarded a card this way draws a card. If a creature card was discarded this way, you create a 1/2 white Moogle creature token with lifelink. Then if a noncreature card was discarded this way, put a +1/+1 counter on each Moogle you control.
pub fn card() -> CardDefinition {
    let discarded = || ObjectFilter::in_zone(FilterZone::Any).among(Objects::named("discarded"));
    CardDefinition::creature(MOG_MOOGLE_WARRIOR, "Mog, Moogle Warrior", "{1}{R}{W}", &["Moogle", "Warrior"], 1, 2)
        .legendary()
        .with_keywords(&[Keyword::Lifelink])
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::seq(vec![
                    // Rule 101.4: chosen in turn, discarded together.
                    Effect::DiscardAnyNumber {
                        player: PlayerRef::EachPlayer,
                        max: Some(Amount::Fixed(1)),
                    }
                    .named("discarded"),
                    Effect::ForEachPlayer {
                        players: PlayerRef::EachPlayer,
                        effect: Box::new(Effect::when(
                            Condition::Happened {
                                event: EventFilter::new(EventKind::Discarded)
                                    .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                                window: Window::ThisResolution,
                            },
                            Effect::DrawCards {
                                player: PlayerRef::ThatPlayer,
                                count: Amount::Fixed(1),
                            },
                        )),
                    },
                    Effect::when(
                        one_exists(discarded().with_type(CardType::Creature)),
                        Effect::create_tokens(token("fic", token_ids::MOOGLE), 1),
                    ),
                    Effect::when(
                        one_exists(discarded().not_type(CardType::Creature)),
                        plus_one_counter(Objects::Matching(
                            ObjectFilter::permanent().subtype("Moogle").you_control(),
                        )),
                    ),
                ]),
            )
            .with_text("Dance — At the beginning of your end step, each player may discard a card. Each player who discarded a card this way draws a card. If a creature card was discarded this way, you create a 1/2 white Moogle creature token with lifelink. Then if a noncreature card was discarded this way, put a +1/+1 counter on each Moogle you control."),
        )
}
