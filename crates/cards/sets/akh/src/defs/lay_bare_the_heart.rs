use crate::ids::LAY_BARE_THE_HEART;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Lay Bare the Heart: Target opponent reveals their hand. You choose a nonlegendary, nonland card from it. That player discards that card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LAY_BARE_THE_HEART, "Lay Bare the Heart", "{1}{B}").spell(
        vec![TargetSpec::opponent()],
        {
            let hand = || ObjectFilter::card_in_hand().controlled_by_target(0);
            Effect::seq(vec![
                // Rule 701.20a.
                Effect::Reveal(Objects::Matching(hand())),
                Effect::ChooseObjects {
                    add_to_chosen: false,
                    chooser: PlayerRef::Controller,
                    filter: hand()
                        .not_type(CardType::Land)
                        .not_supertype(Supertype::Legendary),
                    count: Amount::Fixed(1),
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }
                .named("chosen"),
                Effect::DiscardObjects(Objects::named("chosen")),
            ])
        },
    )
}
