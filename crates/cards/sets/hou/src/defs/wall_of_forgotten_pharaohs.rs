use crate::helpers::*;
use crate::ids::WALL_OF_FORGOTTEN_PHARAOHS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wall of Forgotten Pharaohs: Defender
// {T}: This creature deals 1 damage to target player or planeswalker. Activate only if you control a Desert or there is a Desert card in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALL_OF_FORGOTTEN_PHARAOHS, "Wall of Forgotten Pharaohs", "{2}", &["Wall"], 0, 4)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(Condition::Any(vec![
        control_at_least(ObjectFilter::permanent().subtype("Desert"), 1),
        Condition::AmountAtLeast {
            amount: count(ObjectFilter::card_in_graveyard().you_own().subtype("Desert")),
            n: 1,
        },
    ])),
                ..ActivatedAbility::new(
                    vec![Cost::Tap],
                    vec![TargetSpec::player_or_planeswalker()],
                    Effect::damage(1, 0),
                )
            })
            .with_text("{T}: This creature deals 1 damage to target player or planeswalker. Activate only if you control a Desert or there is a Desert card in your graveyard."),
        )
}
