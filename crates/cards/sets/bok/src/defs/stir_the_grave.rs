use crate::ids::STIR_THE_GRAVE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Stir the Grave: Return target creature card with mana value X or less from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STIR_THE_GRAVE, "Stir the Grave", "{X}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .with_type(CardType::Creature)
                .you_own()
                .max_mana_value_amount(Amount::X),
        )],
        Effect::put_onto_battlefield(Objects::Target(0)),
    )
}
