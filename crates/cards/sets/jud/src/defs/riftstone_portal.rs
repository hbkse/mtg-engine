use crate::helpers::*;
use crate::ids::RIFTSTONE_PORTAL;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Riftstone Portal: {T}: Add {C}.
// As long as this card is in your graveyard, lands you control have "{T}: Add {G} or {W}."
pub fn card() -> CardDefinition {
    CardDefinition::land(RIFTSTONE_PORTAL, "Riftstone Portal")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        // Rule 113.6b: it works from the graveyard (and only there).
        .with_ability(Ability::as_long_as(
            Condition::this_card_in_your_graveyard(),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
                ability: Box::new(mana_ability(
                    vec![Cost::Tap],
                    Effect::produce(ManaProduce::Choice {
                        options: vec![ManaType::Green, ManaType::White],
                        count: 1,
                    }),
                )),
            },
        ))
}
