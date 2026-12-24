use crate::ids::ISHGARD_THE_HOLY_SEE_FAITH_GRIEF;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ishgard, the Holy See: This land enters tapped.
// {T}: Add {W}.
// // Faith & Grief: Return up to two target artifact and/or enchantment cards from your graveyard to your hand. (Then exile this card. You may play the land later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::land(ISHGARD_THE_HOLY_SEE_FAITH_GRIEF, "Ishgard, the Holy See")
        .with_subtypes(&["Town"])
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::White))
        .with_adventure(
            CardDefinition::sorcery(
                ISHGARD_THE_HOLY_SEE_FAITH_GRIEF,
                "Faith & Grief",
                "{3}{W}{W}",
            )
            .with_subtypes(&["Adventure"])
            .spell(
                vec![
                    TargetSpec::object(
                        ObjectFilter::card_in_graveyard()
                            .you_control()
                            .any_type(&[CardType::Artifact, CardType::Enchantment]),
                    )
                    .up_to(Amount::Fixed(2)),
                ],
                Effect::ReturnToHand(Objects::EachTarget),
            ),
        )
}
