use crate::ids::FACELESS_ONE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Faceless One: If Faceless One is your commander, choose a color before the game begins. Faceless One is the chosen color.
// Choose a Background (You can have a Background as a second commander.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(FACELESS_ONE, "Faceless One", "{5}", &["Background"], 3, 3)
        .also_type(CardType::Enchantment)
        .legendary()
        // Rules 105.3, 607.2d: the color chosen before the game begins, if
        // it's your commander. It never is here (903.3: this engine plays no
        // Commander games), so no color is chosen and it stays colorless.
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached_self(),
            changes: CharacteristicChanges {
                set_chosen_color: true,
                ..Default::default()
            },
        }))
        .with_keywords(&[Keyword::ChooseABackground])
}
