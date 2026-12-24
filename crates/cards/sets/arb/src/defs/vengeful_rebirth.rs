use crate::ids::VENGEFUL_REBIRTH;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Vengeful Rebirth: Return target card from your graveyard to your hand. If you return a nonland card to your hand this way, Vengeful Rebirth deals damage equal to that card's mana value to any target.
// Exile Vengeful Rebirth.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VENGEFUL_REBIRTH, "Vengeful Rebirth", "{4}{R}{G}").spell(
        vec![
            TargetSpec::object(ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::You)),
            TargetSpec::any_target().separate_word(),
        ],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)).named("returned"),
            Effect::when(
                Condition::Matches {
                    what: Objects::named("returned"),
                    filter: ObjectFilter::card_in_hand().not_type(CardType::Land),
                },
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(1),
                    amount: Amount::Quantity {
                        of: Objects::named("returned"),
                        what: Quantity::ManaValue,
                    },
                },
            ),
            Effect::exile(Objects::This),
        ]),
    )
}
