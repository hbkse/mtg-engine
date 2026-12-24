use crate::ids::WHIMS_OF_THE_FATES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, Objects, PlayerRef};

// Whims of the Fates: Starting with you, each player separates all permanents they control into three piles. Then each player chooses one of their piles at random and sacrifices those permanents. (Piles can be empty.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WHIMS_OF_THE_FATES, "Whims of the Fates", "{5}{R}").spell(
        vec![],
        Effect::seq(vec![
            // Rules 700.3 / 700.3d: each player in turn, starting with the
            // caster, separates their own permanents (which stay on the
            // battlefield) into three piles; one of each player's piles is
            // chosen at random.
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayerStartingWithYou,
                effect: Box::new(Effect::ChosenBy {
                    chooser: PlayerRef::ThatPlayer,
                    effect: Box::new(
                        Effect::separate_piles(
                            CardSource::PermanentsOf(PlayerRef::ThatPlayer),
                            PlayerRef::ThatPlayer,
                            CardDestination::Stay,
                            CardDestination::Stay,
                        )
                        .into_piles(3)
                        .pile_chosen_at_random()
                        .pile_added_to_chosen(),
                    ),
                }),
            }
            .named("pile"),
            // Rules 701.21a / 101.4: all the chosen permanents are
            // sacrificed at once, each by its controller.
            Effect::its_controller_sacrifices(Objects::named("pile")),
        ]),
    )
}
