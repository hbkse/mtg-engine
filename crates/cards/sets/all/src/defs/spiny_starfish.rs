use crate::helpers::*;
use crate::ids::SPINY_STARFISH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Spiny Starfish: {U}: Regenerate this creature.
// At the beginning of each end step, if this creature regenerated this turn, create a 0/1 blue Starfish creature token for each time it regenerated this turn.
pub fn card() -> CardDefinition {
    let regenerated =
        || EventFilter::new(EventKind::Regenerated).object(ObjectFilter::attached_self());
    CardDefinition::creature(SPINY_STARFISH, "Spiny Starfish", "{2}{U}", &["Starfish"], 0,
1).with_ability(
        Ability::activated(vec![mana("{U}")], vec![], Effect::regenerate(Objects::This))
            .with_text("{U}: Regenerate this creature."),
    )
    .with_ability(
        // Rule 603.4: an intervening "if".
        Ability::triggered_if(
            Trigger::step_begins(mtg_engine_core::turn::Step::End, Who::Any),
            Condition::Happened {
                event: regenerated(),
                window: Window::ThisTurn,
            },
            vec![],
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(starfish()),
                count: Amount::CountEvents {
                    event: regenerated(),
                    window: Window::ThisTurn,
                },
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
        )
        .with_text("At the beginning of each end step, if this creature regenerated this turn, create a 0/1 blue Starfish creature token for each time it regenerated this turn."),
    )
}

/// The Starfish token (no Scryfall token set prints it).
fn starfish() -> CardDefinition {
    CardDefinition::creature_token(
        "Starfish",
        &[mtg_engine_core::mana::Color::Blue],
        &["Starfish"],
        0,
        1,
    )
}
