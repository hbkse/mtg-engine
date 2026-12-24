use crate::ids::BEND_OR_BREAK;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bend or Break: Each player separates all nontoken lands they control into two piles. For each player, one of their piles is chosen by one of their opponents of their choice. Destroy all lands in the chosen piles. Tap all lands in the other piles.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BEND_OR_BREAK, "Bend or Break", "{3}{R}").spell(
        vec![],
        Effect::seq(vec![
            // Rules 101.4 / 700.3: each player in turn separates their own;
            // no pile is chosen until everyone has.
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::ChosenBy {
                    chooser: PlayerRef::ThatPlayer,
                    effect: Box::new(
                        Effect::separate_piles(
                            CardSource::Matching(nontoken_lands().controlled_by_that_player()),
                            PlayerRef::EachOtherThanThatPlayer,
                            CardDestination::Stay,
                            CardDestination::Stay,
                        )
                        .pile_chosen_later(),
                    ),
                }),
            }
            .named("pile"),
            // Rule 102.2: each player's one opponent chooses, the active
            // player first.
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::ChoosePile {
                    piles: [
                        Objects::Matching(theirs().among(Objects::named("pile"))),
                        Objects::Matching(theirs().with(!Predicate::Is(Objects::named("pile")))),
                    ],
                    chooser: PlayerRef::ThatPlayer,
                    chosen: CardDestination::Stay,
                    other: CardDestination::Stay,
                    add_to_chosen: true,
                }),
            }
            .named("chosen"),
            Effect::Destroy(Objects::named("chosen")),
            Effect::Tap(Objects::Matching(
                nontoken_lands().other_than(Objects::named("chosen")),
            )),
        ]),
    )
}

fn nontoken_lands() -> ObjectFilter {
    ObjectFilter::permanent()
        .with_type(CardType::Land)
        .token(false)
}

/// The lands separated by the opponent of the player choosing.
fn theirs() -> ObjectFilter {
    nontoken_lands().with(!Predicate::Controller(ControllerFilter::ThatPlayer))
}
