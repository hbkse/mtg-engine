use crate::helpers::*;
use crate::ids::MIKEY_MONA_MUTANT_SITTERS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mikey & Mona, Mutant Sitters: When Mikey & Mona enter, choose one or both. Each mode must target a different player.
// • Target player chooses a creature they control and puts two +1/+1 counters on it.
// • Target player returns a creature or land card from their graveyard to their hand.
pub fn card() -> CardDefinition {
    // Rule 115.3, as the text says: each mode's player is a different one.
    let target_player = || vec![TargetSpec::player().each_different()];
    CardDefinition::creature(
        MIKEY_MONA_MUTANT_SITTERS,
        "Mikey & Mona, Mutant Sitters",
        "{2}{G}",
        &["Mutant", "Ninja", "Turtle", "Lizard"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered_modal_choose(
            Trigger::this_enters(),
            None,
            2,
            vec![
                (
                    target_player(),
                    // Rules 608.2c / 122.6: that player puts them.
                    Effect::performed_by(
                        PlayerRef::Target(0),
                        Effect::seq(vec![
                            Effect::choose_objects(
                                PlayerRef::Target(0),
                                ObjectFilter::creature().controlled_by_target(0),
                                1,
                            )
                            .named("chosen"),
                            plus_one(Objects::named("chosen"), 2),
                        ]),
                    ),
                ),
                (
                    target_player(),
                    Effect::ChooseCards {
                        chooser: PlayerRef::Target(0),
                        from: CardSource::GraveyardOf(PlayerRef::Target(0)),
                        filter: ObjectFilter::card_in_graveyard()
                            .any_type(&[CardType::Creature, CardType::Land]),
                        min: 1,
                        max: 1,
                        destination: CardDestination::Hand,
                        rest: RestDestination::Stay,
                        together: vec![],
                    },
                ),
            ],
        )
        .choosing_at_least(1)
        .with_text("When Mikey & Mona enter, choose one or both. Each mode must target a different player.\n• Target player chooses a creature they control and puts two +1/+1 counters on it.\n• Target player returns a creature or land card from their graveyard to their hand."),
    )
}
