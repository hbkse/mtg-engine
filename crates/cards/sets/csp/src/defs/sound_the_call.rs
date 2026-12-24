use crate::helpers::*;
use crate::ids::SOUND_THE_CALL;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Sound the Call: Create a 1/1 green Wolf creature token. It has "This token gets +1/+1 for each card named Sound the Call in each graveyard."
pub fn card() -> CardDefinition {
    let named = || count(ObjectFilter::card_in_graveyard().named("Sound the Call"));
    // No Scryfall counterpart with this text: defined inline.
    let wolf = CardDefinition::creature_token("Wolf", &[Color::Green], &["Wolf"], 1, 1)
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: named(),
            toughness: named(),
        }));
    CardDefinition::sorcery(SOUND_THE_CALL, "Sound the Call", "{2}{G}")
        .spell(vec![], Effect::create_tokens(wolf, 1))
}
