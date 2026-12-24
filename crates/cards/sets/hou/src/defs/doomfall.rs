use crate::ids::DOOMFALL;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Doomfall: Choose one —
// • Target opponent exiles a creature they control.
// • Target opponent reveals their hand. You choose a nonland card from it. Exile that card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DOOMFALL, "Doomfall", "{2}{B}").modal(vec![
        (
            vec![TargetSpec::opponent()],
            // Rule 608.2d: that player chooses (it isn't targeted).
            Effect::ForEachPlayer {
                players: PlayerRef::Target(0),
                effect: Box::new(Effect::seq(vec![
                    Effect::choose_objects(
                        PlayerRef::ThatPlayer,
                        ObjectFilter::creature().controlled_by(ControllerFilter::ThatPlayer),
                        1,
                    )
                    .named("chosen"),
                    Effect::exile(Objects::named("chosen")),
                ])),
            },
        ),
        (vec![TargetSpec::opponent()], {
            let hand = || ObjectFilter::card_in_hand().controlled_by_target(0);
            Effect::seq(vec![
                // Rule 701.20a.
                Effect::Reveal(Objects::Matching(hand())),
                Effect::ChooseObjects {
                    add_to_chosen: false,
                    chooser: PlayerRef::Controller,
                    filter: hand().not_type(CardType::Land),
                    count: Amount::Fixed(1),
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }
                .named("chosen"),
                Effect::exile(Objects::named("chosen")),
            ])
        }),
    ])
}
