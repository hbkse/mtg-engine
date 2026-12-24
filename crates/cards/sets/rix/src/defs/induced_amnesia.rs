use crate::ids::INDUCED_AMNESIA;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, TargetSpec};

// Induced Amnesia: When this enchantment enters, target player exiles all cards from their hand face down, then draws that many cards.
// When this enchantment is put into a graveyard from the battlefield, return the exiled cards to their owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(INDUCED_AMNESIA, "Induced Amnesia", "{2}{U}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::player()],
                Effect::seq(vec![
                    Effect::ExileFaceDownWithSource(Objects::Matching(
                        ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0)),
                    )).named("exiled"),
                    Effect::DrawCards {
                        player: PlayerRef::Target(0),
                        count: Amount::named("exiled"),
                    },
                ]),
            )
            .with_text("When this enchantment enters, target player exiles all cards from their hand face down, then draws that many cards."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::put_into_graveyard_from(ObjectFilter::attached_self(), FilterZone::Battlefield),
                vec![],
                Effect::ReturnToHand(Objects::ExiledWithThis),
            )
            .with_text("When this enchantment is put into a graveyard from the battlefield, return the exiled cards to their owner's hand."),
        )
}
