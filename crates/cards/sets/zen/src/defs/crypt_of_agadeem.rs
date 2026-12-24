use crate::helpers::*;
use crate::ids::CRYPT_OF_AGADEEM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Crypt of Agadeem: This land enters tapped.
// {T}: Add {B}.
// {2}, {T}: Add {B} for each black creature card in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::land(CRYPT_OF_AGADEEM, "Crypt of Agadeem")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Black))
        .with_ability(mana_ability(
            vec![mana("{2}"), Cost::Tap],
            Effect::produce(ManaProduce::Per {
                mana: ManaType::Black,
                filter: ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Creature)
                    .color(Color::Black)
                    .you_own(),
            }),
        ))
}
