use crate::helpers::*;
use crate::ids::SPARKSHAPER_VISIONARY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Sparkshaper Visionary: At the beginning of combat on your turn, choose any number of target planeswalkers you control. Until end of turn, they become 3/3 blue Bird creatures with flying, hexproof, and "Whenever this creature deals combat damage to a player, scry 1." (They're no longer planeswalkers. Loyalty abilities can still be activated.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPARKSHAPER_VISIONARY, "Sparkshaper Visionary", "{2}{U}", &["Human", "Wizard"], 0, 5)
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![TargetSpec::object(planeswalkers_you_control()).any_number()],
                // Rule 205.1a: "They're no longer planeswalkers."
                Effect::until_end_of_turn(
                    Objects::EachTarget,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        set_types: Some(vec![CardType::Creature]),
                        set_subtypes: Some(vec!["Bird".to_string()]),
                        set_colors: Some(vec![Color::Blue]),
                        set_base_pt: Some((3, 3)),
                        add_abilities: vec![
                            Ability::Keyword(Keyword::Flying),
                            Ability::Keyword(Keyword::Hexproof),
                            Ability::triggered(
                                Trigger::this_deals_combat_damage_to_player(),
                                vec![],
                                Effect::scry(1),
                            )
                            .with_text("Whenever this creature deals combat damage to a player, scry 1."),
                        ],
                        ..Default::default()
                    }),
                ),
            )
            .with_text("At the beginning of combat on your turn, choose any number of target planeswalkers you control. Until end of turn, they become 3/3 blue Bird creatures with flying, hexproof, and \"Whenever this creature deals combat damage to a player, scry 1.\" (They're no longer planeswalkers. Loyalty abilities can still be activated.)"),
        )
}
