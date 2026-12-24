use crate::ids::SEEDS_OF_RENEWAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Seeds of Renewal: Undaunted (This spell costs {1} less to cast for each opponent.)
// Return up to two target cards from your graveyard to your hand. Exile Seeds of Renewal.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SEEDS_OF_RENEWAL, "Seeds of Renewal", "{6}{G}")
        .with_ability(Ability::undaunted())
        .spell(
            vec![
                TargetSpec::object(ObjectFilter::card_in_graveyard().you_own())
                    .up_to(Amount::Fixed(2)),
            ],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::EachTarget),
                Effect::exile(Objects::This),
            ]),
        )
}
