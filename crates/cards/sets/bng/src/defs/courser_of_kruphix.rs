use crate::ids::COURSER_OF_KRUPHIX;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Courser of Kruphix: Play with the top card of your library revealed. You may play lands from the top of your library. Landfall — Whenever a land you control enters, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COURSER_OF_KRUPHIX,
        "Courser of Kruphix",
        "{1}{G}{G}",
        &["Centaur"],
        2,
        4,
    )
    .also_type(CardType::Enchantment)
    .with_ability(Ability::Static(StaticAbility::PlayWithTopCardRevealed))
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_library()
            .you_control()
            .with_type(CardType::Land)
            .top_of_library(),
        cast_only: false,
        free: false,
        once_per_type: false,
        condition: None,
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            ),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Landfall — Whenever a land you control enters, you gain 1 life."),
    )
}
