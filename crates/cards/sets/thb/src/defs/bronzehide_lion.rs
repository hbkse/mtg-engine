use crate::helpers::*;
use crate::ids::BRONZEHIDE_LION;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};

// Bronzehide Lion: {G}{W}: This creature gains indestructible until end of turn.
// When this creature dies, return it to the battlefield. It's an Aura enchantment with enchant creature you control and "{G}{W}: Enchanted creature gains indestructible until end of turn," and it loses all other abilities.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BRONZEHIDE_LION, "Bronzehide Lion", "{G}{W}", &["Cat"], 3, 3)
        .with_ability(
            Ability::activated(
                vec![mana("{G}{W}")],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Indestructible),
            )
            .with_text("{G}{W}: This creature gains indestructible until end of turn."),
        )
        .with_ability(
            Ability::when_dies(Effect::seq(vec![
                // Rules 611.2e / 303.4f: an Aura as it enters, attached to
                // a creature you control its controller chooses (303.4g:
                // with none, it stays in the graveyard).
                Effect::EntersWith {
                    what: Objects::This,
                    changes: CharacteristicChanges {
                        set_types: Some(vec![CardType::Enchantment]),
                        set_subtypes: Some(strings(&["Aura"])),
                        lose_all_abilities: true,
                        add_abilities: vec![
                            Ability::Enchant(creatures_you_control()),
                            Ability::activated(
                                vec![mana("{G}{W}")],
                                vec![],
                                Effect::gain_keyword(Objects::Attached, Keyword::Indestructible),
                            )
                            .with_text("{G}{W}: Enchanted creature gains indestructible until end of turn"),
                        ],
                        ..Default::default()
                    },
                },
                Effect::PutOntoBattlefield {
                    what: Objects::This,
                    owner_controls: false,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                },
            ]))
            .with_text("When this creature dies, return it to the battlefield. It's an Aura enchantment with enchant creature you control and \"{G}{W}: Enchanted creature gains indestructible until end of turn,\" and it loses all other abilities."),
        )
}
