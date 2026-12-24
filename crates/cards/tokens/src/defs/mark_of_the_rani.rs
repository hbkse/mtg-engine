use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

/// Mark of the Rani: a red Aura enchantment token with enchant creature and
/// "Enchanted creature gets +2/+2 and is goaded."
pub fn token() -> CardDefinition {
    let mut token = CardDefinition::artifact_token("Mark of the Rani", &["Aura"]);
    token.types = vec![CardType::Enchantment];
    token
        .with_color_indicator(&[Color::Red])
        .with_ability(Ability::enchant(ObjectFilter::creature()))
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
        // Rule 701.15a-b: goaded by the Aura's controller, for as long as
        // the Aura is attached to it.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::Goaded,
        }))
}
