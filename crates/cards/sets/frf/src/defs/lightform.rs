use crate::ids::LIGHTFORM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;

// Lightform: When this enchantment enters, it becomes an Aura with enchant creature. Manifest the top card of your library and attach this enchantment to it. (To manifest a card, put it onto the battlefield face down as a 2/2 creature. Turn it face up any time for its mana cost if it's a creature card.)
// Enchanted creature has flying and lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LIGHTFORM, "Lightform", "{1}{W}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                // Rules 205.1a, 303.4: it becomes an Aura with enchant
                // creature (no Aura is cast, so nothing targets), then is
                // attached to the manifested creature; unattached, it's put
                // into its owner's graveyard (704.5m).
                Effect::seq(vec![
                    Effect::Continuous {
                        what: Objects::This,
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_subtypes: vec!["Aura".into()],
                            add_abilities: vec![Ability::Enchant(ObjectFilter::creature())],
                            ..Default::default()
                        }),
                        until_end_of_turn: false,
                    },
                    Effect::manifest_top(1).named("manifested"),
                    Effect::Attach {
                        what: Objects::This,
                        to: Objects::named("manifested"),
                    },
                ]),
            )
            .with_text("When this enchantment enters, it becomes an Aura with enchant creature. Manifest the top card of your library and attach this enchantment to it."),
        )
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        }))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::Keyword(Keyword::Lifelink)),
        }))
}
