use crate::ids::VIRTUE_OF_STRENGTH_GARENBRIG_GROWTH;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Virtue of Strength: If you tap a basic land for mana, it produces three times as much of that mana instead.
// // Garenbrig Growth: Return target creature or land card from your graveyard to your hand. (Then exile this card. You may cast the enchantment later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        VIRTUE_OF_STRENGTH_GARENBRIG_GROWTH,
        "Virtue of Strength",
        "{5}{G}{G}",
    )
    // Rule 106.12b.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::tapped_for_mana(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .supertype(Supertype::Basic)
                .you_control(),
        ),
        instead: Instead::Triple,
    }))
    .with_adventure(
        CardDefinition::sorcery(
            VIRTUE_OF_STRENGTH_GARENBRIG_GROWTH,
            "Garenbrig Growth",
            "{G}",
        )
        .with_subtypes(&["Adventure"])
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Creature)
                    .with_type(CardType::Land),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        ),
    )
}
