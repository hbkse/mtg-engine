use crate::helpers::*;
use crate::ids::WORDS_OF_WIND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Words of Wind: {1}: The next time you would draw a card this turn, each player returns a permanent they control to its owner's hand instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WORDS_OF_WIND, "Words of Wind", "{2}{U}").with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![],
            next_draw_becomes(Effect::seq(vec![
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::ChooseObjects {
                        chooser: PlayerRef::ThatPlayer,
                        filter: ObjectFilter::permanent().controlled_by_that_player(),
                        count: Amount::Fixed(1),
                        add_to_chosen: true,
                        per_type: false,
                        up_to: false,
                        together: vec![],
                    }),
                }
                .named("chosen"),
                Effect::ReturnToHand(Objects::named("chosen")),
            ])),
        )
        .with_text("{1}: The next time you would draw a card this turn, each player returns a permanent they control to its owner's hand instead."),
    )
}
