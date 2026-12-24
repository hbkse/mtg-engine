use crate::ids::WITCH_KING_OF_ANGMAR;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{EventRole, ObjectFilter};

// Witch-king of Angmar: Flying
// Whenever one or more creatures deal combat damage to you, each opponent sacrifices a creature of their choice that dealt combat damage to you this turn. The Ring tempts you.
// Discard a card: Witch-king of Angmar gains indestructible until end of turn. Tap him.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WITCH_KING_OF_ANGMAR,
        "Witch-king of Angmar",
        "{3}{B}{B}",
        &["Wraith", "Noble"],
        5,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            // Rule 603.2c: once for all the damage dealt at the same time.
            Trigger::player_dealt_damage(Who::You, Some(true)),
            vec![],
            Effect::seq(vec![
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachOpponent,
                    // The filter is judged for the player who sacrifices,
                    // whose opponent is you.
                    filter: ObjectFilter::creature().events_this_turn(
                        EventFilter::player_dealt_damage(Who::Opponent, Some(true)),
                        EventRole::Source,
                    ),
                    count: Amount::Fixed(1),
                },
                Effect::ring_tempts_you(),
            ]),
        )
        .with_text("Whenever one or more creatures deal combat damage to you, each opponent sacrifices a creature of their choice that dealt combat damage to you this turn. The Ring tempts you."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::DiscardCard],
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::This, Keyword::Indestructible),
                Effect::Tap(Objects::This),
            ]),
        )
        .with_text("Discard a card: Witch-king of Angmar gains indestructible until end of turn. Tap him."),
    )
}
