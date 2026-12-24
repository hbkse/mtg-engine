use crate::helpers::*;
use crate::ids::VOLCANIC_VISION;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Volcanic Vision: Return target instant or sorcery card from your graveyard to your hand. Volcanic Vision deals damage equal to that card's mana value to each creature your opponents control. Exile Volcanic Vision.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VOLCANIC_VISION, "Volcanic Vision", "{5}{R}{R}").spell(
        vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(opponents_creatures()),
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::ManaValue,
                },
            },
            Effect::exile(Objects::This),
        ]),
    )
}
