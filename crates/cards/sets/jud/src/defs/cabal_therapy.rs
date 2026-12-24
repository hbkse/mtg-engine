use crate::helpers::*;
use crate::ids::CABAL_THERAPY;
use mtg_engine_core::ability::{Ability, Cost, EnterChoiceKind, KeywordCost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cabal Therapy: Choose a nonland card name. Target player reveals their hand and discards all cards with that name.
// Flashback—Sacrifice a creature. (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    let hand = || ObjectFilter::card_in_hand().controlled_by_target(0);
    CardDefinition::sorcery(CABAL_THERAPY, "Cabal Therapy", "{B}")
        .spell(
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::ChooseCardName(EnterChoiceKind::NonlandCardName),
                Effect::Reveal(Objects::Matching(hand())),
                Effect::DiscardObjects(Objects::Matching(hand().chosen_name())),
            ]),
        )
        .with_ability(Ability::Flashback(KeywordCost::Mana(ManaCost::default())))
        .with_ability(Ability::FlashbackAdditionalCost(Cost::SacrificeMatching(
            creatures_you_control(),
        )))
}
