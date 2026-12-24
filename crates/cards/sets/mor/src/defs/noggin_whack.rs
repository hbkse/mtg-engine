use crate::ids::NOGGIN_WHACK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Noggin Whack: Prowl {1}{B} (You may cast this for its prowl cost if you dealt combat damage to a player this turn with a Rogue.)
// Target player reveals three cards from their hand. You choose two of them. That player discards those cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NOGGIN_WHACK, "Noggin Whack", "{2}{B}{B}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Rogue"])
        .with_ability(Ability::prowl("{1}{B}"))
        .spell(
            vec![TargetSpec::player()],
            Effect::seq(vec![
                // The target player picks the three (all of them with fewer).
                Effect::ChooseObjects {
                    chooser: PlayerRef::Target(0),
                    filter: ObjectFilter::card_in_hand().controlled_by_target(0),
                    count: Amount::Fixed(3),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }
                .named("chosen"),
                Effect::Reveal(Objects::named("chosen")).named("revealed"),
                // You choose two of the revealed cards.
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_hand()
                        .controlled_by_target(0)
                        .among(Objects::named("revealed")),
                    count: Amount::Fixed(2),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }
                .named("picked"),
                Effect::DiscardObjects(Objects::named("picked")),
            ]),
        )
}
