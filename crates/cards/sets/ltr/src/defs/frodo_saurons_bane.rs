use crate::helpers::*;
use crate::ids::FRODO_SAURONS_BANE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Frodo, Sauron's Bane: {W/B}{W/B}: If Frodo is a Citizen, it becomes a Halfling Scout with base power and toughness 2/3 and lifelink.
// {B}{B}{B}: If Frodo is a Scout, it becomes a Halfling Rogue with "Whenever this creature deals combat damage to a player, that player loses the game if the Ring has tempted you four or more times this game. Otherwise, the Ring tempts you."
pub fn card() -> CardDefinition {
    let is = |subtype: &str| Condition::Matches {
        what: Objects::This,
        filter: ObjectFilter::permanent().subtype(subtype),
    };
    // Rules 205.1a, 611.2a: it loses its other creature types, with no duration.
    let becomes = |changes| Effect::Continuous {
        what: Objects::This,
        kind: ContinuousEffectKind::Characteristics(changes),
        until_end_of_turn: false,
    };
    CardDefinition::creature(FRODO_SAURONS_BANE, "Frodo, Sauron's Bane", "{W}", &["Halfling", "Citizen"], 1, 2)
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{W/B}{W/B}")],
            vec![],
            Effect::when(
                is("Citizen"),
                becomes(CharacteristicChanges {
                    set_subtypes: Some(strings(&["Halfling", "Scout"])),
                    set_base_pt: Some((2, 3)),
                    add_abilities: vec![Ability::Keyword(Keyword::Lifelink)],
                    ..Default::default()
                }),
            ),
        )
        .with_text("{W/B}{W/B}: If Frodo is a Citizen, it becomes a Halfling Scout with base power and toughness 2/3 and lifelink."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}{B}{B}")],
            vec![],
            Effect::when(
                is("Scout"),
                becomes(CharacteristicChanges {
                    set_subtypes: Some(strings(&["Halfling", "Rogue"])),
                    add_abilities: vec![Ability::triggered(
                        Trigger::this_deals_combat_damage_to_player(),
                        vec![],
                        Effect::if_else(
                            Condition::ring_tempted_you(4),
                            Effect::LoseGame {
                                player: PlayerRef::Triggering,
                            },
                            Effect::ring_tempts_you(),
                        ),
                    )
                    .with_text("Whenever this creature deals combat damage to a player, that player loses the game if the Ring has tempted you four or more times this game. Otherwise, the Ring tempts you.")],
                    ..Default::default()
                }),
            ),
        )
        .with_text("{B}{B}{B}: If Frodo is a Scout, it becomes a Halfling Rogue with \"Whenever this creature deals combat damage to a player, that player loses the game if the Ring has tempted you four or more times this game. Otherwise, the Ring tempts you.\""),
    )
}
