use crate::helpers::*;
use crate::ids::OLD_GROWTH_TROLL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CharacteristicChanges, Effect, ManaProduce, Objects, PlayerRef,
};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Old-Growth Troll: Trample
// When Old-Growth Troll dies, if it was a creature, return it to the battlefield. It's an Aura enchantment with enchant Forest you control and "Enchanted Forest has '{T}: Add {G}{G}' and '{1}, {T}, Sacrifice this land: Create a tapped 4/4 green Troll Warrior creature token with trample.'"
pub fn card() -> CardDefinition {
    let forest_has = |ability: Ability| {
        Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(ability),
        })
    };
    CardDefinition::creature(
        OLD_GROWTH_TROLL,
        "Old-Growth Troll",
        "{G}{G}{G}",
        &["Troll", "Warrior"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            // Rule 603.10a: "if it was a creature" as it last existed.
            Trigger::dies(ObjectFilter::attached_self().with_type(CardType::Creature)),
            vec![],
            Effect::seq(vec![
                // Rules 611.2e / 303.4f: an Aura as it enters, attached to
                // a Forest you control its controller chooses (303.4g: with
                // none, it stays in the graveyard). It keeps its other
                // abilities.
                Effect::EntersWith {
                    what: Objects::Triggering,
                    changes: CharacteristicChanges {
                        set_types: Some(vec![CardType::Enchantment]),
                        set_subtypes: Some(strings(&["Aura"])),
                        add_abilities: vec![
                            Ability::Enchant(
                                ObjectFilter::permanent().subtype("Forest").you_control(),
                            ),
                            forest_has(mana_ability(
                                vec![Cost::Tap],
                                Effect::produce(ManaProduce::Fixed(vec![
                                    ManaType::Green,
                                    ManaType::Green,
                                ])),
                            )),
                            forest_has(
                                Ability::activated(
                                    vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis],
                                    vec![],
                                    Effect::CreateTokens {
                                        player: PlayerRef::Controller,
                                        token: Box::new(token("khm", token_ids::TROLL_WARRIOR)),
                                        count: Amount::Fixed(1),
                                        tapped: true,
                                        counters: vec![],
                                        attached_to: None,
                                    },
                                )
                                .with_text("{1}, {T}, Sacrifice this land: Create a tapped 4/4 green Troll Warrior creature token with trample."),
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
        .with_text("When Old-Growth Troll dies, if it was a creature, return it to the battlefield. It's an Aura enchantment with enchant Forest you control and \"Enchanted Forest has '{T}: Add {G}{G}' and '{1}, {T}, Sacrifice this land: Create a tapped 4/4 green Troll Warrior creature token with trample.'\""),
    )
}
