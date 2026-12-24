use crate::ids::WRATH_OF_THE_SKIES;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Wrath of the Skies: You get X {E} (energy counters), then you may pay any amount of {E}. Destroy each artifact, creature, and enchantment with mana value less than or equal to the amount of {E} paid this way.
pub fn card() -> CardDefinition {
    let destroy = |paid: Amount| {
        Box::new(Effect::Destroy(Objects::Matching(
            ObjectFilter::permanent()
                .any_type(&[
                    CardType::Artifact,
                    CardType::Creature,
                    CardType::Enchantment,
                ])
                .max_mana_value_amount(paid),
        )))
    };
    CardDefinition::sorcery(WRATH_OF_THE_SKIES, "Wrath of the Skies", "{X}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::energy(PlayerRef::Controller, Amount::X),
            // Rules 107.14 / 118.12: the amount paid is `Amount::X`; paying
            // none still destroys what has mana value 0 (ruling).
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::AnyAmountOfEnergy,
                then: Some(destroy(Amount::X)),
                otherwise: Some(destroy(Amount::Fixed(0))),
            },
        ]),
    )
}
