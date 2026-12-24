use crate::ids::DEATH_DENIED;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Death Denied: Return X target creature cards from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEATH_DENIED, "Death Denied", "{X}{B}{B}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![
                TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Creature)
                        .you_own(),
                )
                .exactly(Amount::X),
            ],
            Effect::ReturnToHand(Objects::EachTarget),
        )
}
