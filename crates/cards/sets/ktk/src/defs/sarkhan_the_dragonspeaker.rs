use crate::helpers::*;
use crate::ids::SARKHAN_THE_DRAGONSPEAKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Sarkhan, the Dragonspeaker: +1: Until end of turn, Sarkhan becomes a legendary 4/4 red Dragon creature with flying, indestructible, and haste. (He doesn't lose loyalty while he's not a planeswalker.)
// −3: Sarkhan deals 4 damage to target creature.
// −6: You get an emblem with "At the beginning of your draw step, draw two additional cards" and "At the beginning of your end step, discard your hand."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        SARKHAN_THE_DRAGONSPEAKER,
        "Sarkhan, the Dragonspeaker",
        "{3}{R}{R}",
        "Sarkhan",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::until_end_of_turn(
                Objects::This,
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_types: Some(vec![CardType::Creature]),
                    set_subtypes: Some(strings(&["Dragon"])),
                    add_supertypes: vec![Supertype::Legendary],
                    set_colors: Some(vec![Color::Red]),
                    set_base_pt: Some((4, 4)),
                    add_abilities: vec![
                        Ability::Keyword(Keyword::Flying),
                        Ability::Keyword(Keyword::Indestructible),
                        Ability::Keyword(Keyword::Haste),
                    ],
                    ..Default::default()
                }),
            ),
        )
        .with_text("+1: Until end of turn, Sarkhan becomes a legendary 4/4 red Dragon creature with flying, indestructible, and haste."),
    )
    .with_ability(
        Ability::loyalty(-3, vec![TargetSpec::creature()], Effect::damage(4, 0))
            .with_text("−3: Sarkhan deals 4 damage to target creature."),
    )
    .with_ability(
        Ability::loyalty(
            -6,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![
                    Ability::triggered(
                        Trigger::step_begins(Step::Draw, Who::You),
                        vec![],
                        Effect::draw(2),
                    )
                    .with_text("At the beginning of your draw step, draw two additional cards"),
                    Ability::triggered(
                        Trigger::step_begins(Step::End, Who::You),
                        vec![],
                        Effect::Discard { player: PlayerRef::Controller, count: None },
                    )
                    .with_text("At the beginning of your end step, discard your hand."),
                ],
            },
        )
        .with_text("−6: You get an emblem with \"At the beginning of your draw step, draw two additional cards\" and \"At the beginning of your end step, discard your hand.\""),
    )
}
