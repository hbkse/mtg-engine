use crate::helpers::*;
use crate::ids::HAROLD_AND_BOB_FIRST_NUMENS;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, ManaProduce, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Harold and Bob, First Numens: Reach, vigilance
// When Harold and Bob dies, if it was a creature, return it to the battlefield. It's an Aura enchantment with enchant Forest you control and "Enchanted Forest has '{T}: Add three mana of any one color. You get two rad counters.'" Harold and Bob loses all other abilities.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HAROLD_AND_BOB_FIRST_NUMENS, "Harold and Bob, First Numens", "{2}{G}", &["Treefolk", "Mutant"], 3, 3)
        .legendary()
        .with_keywords(&[Keyword::Reach, Keyword::Vigilance])
        .with_ability(
            Ability::triggered(
                // Rule 603.10a: "if it was a creature" as it last existed.
                Trigger::dies(ObjectFilter::attached_self().with_type(CardType::Creature)),
                vec![],
                Effect::seq(vec![
                    // Rules 611.2e / 303.4f: an Aura as it enters, attached to
                    // a Forest you control its controller chooses (303.4g:
                    // with none, it stays in the graveyard).
                    Effect::EntersWith {
                        what: Objects::Triggering,
                        changes: CharacteristicChanges {
                            set_types: Some(vec![CardType::Enchantment]),
                            set_subtypes: Some(strings(&["Aura"])),
                            lose_all_abilities: true,
                            add_abilities: vec![
                                Ability::Enchant(
                                    ObjectFilter::permanent().subtype("Forest").you_control(),
                                ),
                                have(
                                    ObjectFilter::attached(),
                                    // Rule 605.1a: a mana ability, rad counters
                                    // and all.
                                    Ability::mana_ability(
                                        vec![Cost::Tap],
                                        Effect::seq(vec![
                                            Effect::produce(ManaProduce::Choice {
                                                options: all_colors(),
                                                count: 3,
                                            }),
                                            Effect::rad_counters(PlayerRef::Controller, 2),
                                        ]),
                                    ),
                                ),
                            ],
                            ..Default::default()
                        },
                    },
                    Effect::PutOntoBattlefield {
                        what: Objects::Triggering,
                        owner_controls: false,
                        tapped: false,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    },
                ]),
            )
            .with_text("When Harold and Bob dies, if it was a creature, return it to the battlefield. It's an Aura enchantment with enchant Forest you control and \"Enchanted Forest has '{T}: Add three mana of any one color. You get two rad counters.'\" Harold and Bob loses all other abilities."),
        )
}
