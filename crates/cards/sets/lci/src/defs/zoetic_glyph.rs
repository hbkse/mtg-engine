use crate::helpers::*;
use crate::ids::ZOETIC_GLYPH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Zoetic Glyph: Enchant artifact
// Enchanted artifact is a Golem creature with base power and toughness 5/4 in addition to its other types.
// When this Aura is put into a graveyard from the battlefield, discover 3. (Exile cards from the top of your library until you exile a nonland card with mana value 3 or less. Cast it without paying its mana cost or put it into your hand. Put the rest on the bottom in a random order.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ZOETIC_GLYPH,
        "Zoetic Glyph",
        "{2}{U}",
        ObjectFilter::permanent().with_type(CardType::Artifact),
    )
    .with_ability(becomes(CharacteristicChanges {
        add_types: vec![CardType::Creature],
        add_subtypes: strings(&["Golem"]),
        set_base_pt: Some((5, 4)),
        ..Default::default()
    }))
    .with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(
                ObjectFilter::attached_self(),
                FilterZone::Battlefield,
            ),
            vec![],
            Effect::discover(PlayerRef::Controller, Amount::Fixed(3)),
        )
        .with_text("When this Aura is put into a graveyard from the battlefield, discover 3."),
    )
}
