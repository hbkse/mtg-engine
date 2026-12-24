use crate::ids::LONG_REST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec, Together};

// Long Rest: Return X target cards with different mana values from your graveyard to your hand. If eight or more cards were returned to your hand this way, your life total becomes equal to your starting life total. Exile Long Rest.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LONG_REST, "Long Rest", "{X}{G}{G}{G}").spell(
        vec![
            TargetSpec::object(ObjectFilter::card_in_graveyard().you_own())
                .exactly(Amount::X)
                .together(Together::DifferentManaValues),
        ],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::EachTarget).named("returned"),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::named("returned"),
                    n: 8,
                },
                Effect::SetLifeTotal {
                    player: PlayerRef::Controller,
                    amount: Amount::StartingLife,
                },
            ),
            Effect::exile(Objects::This),
        ]),
    )
}
