use crate::ids::CEREBRAL_ERUPTION;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Cerebral Eruption: Target opponent reveals the top card of their library. Cerebral Eruption deals damage equal to the revealed card's mana value to that player and each creature that player controls. If a land card is revealed this way, return Cerebral Eruption to its owner's hand.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Target(0),
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::sorcery(CEREBRAL_ERUPTION, "Cerebral Eruption", "{2}{R}{R}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::Reveal(top()),
            // Rule 120.2: one event for the player and their creatures.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Several(vec![
                    DamageTo::Players(PlayerRef::Target(0)),
                    DamageTo::Each(
                        ObjectFilter::creature().controlled_by_target_or_its_controller(0),
                    ),
                ]),
                amount: Amount::Quantity {
                    of: top(),
                    what: Quantity::ManaValue,
                },
            },
            Effect::when(
                Condition::Matches {
                    what: top(),
                    filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                },
                Effect::ReturnToHand(Objects::This),
            ),
        ]),
    )
}
