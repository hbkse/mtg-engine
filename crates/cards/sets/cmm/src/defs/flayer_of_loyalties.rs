use crate::helpers::*;
use crate::ids::FLAYER_OF_LOYALTIES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Flayer of Loyalties: When you cast this spell, gain control of target creature until end of turn. Untap that creature. Until end of turn, it has base power and toughness 10/10 and gains trample, annihilator 2, and haste.
// Annihilator 2 (Whenever this creature attacks, defending player sacrifices two permanents of their choice.)
// Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(FLAYER_OF_LOYALTIES, "Flayer of Loyalties", "{8}{C}{C}", &["Eldrazi"], 10, 10)
        .with_ability(
            Ability::triggered(
                Trigger::you_cast_this_spell(),
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::GainControl {
                        what: Objects::Target(0),
                        player: PlayerRef::Controller,
                        until_end_of_turn: true,
                    },
                    Effect::Untap(Objects::Target(0)),
                    Effect::until_end_of_turn(
                        Objects::Target(0),
                        ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            set_base_pt: Some((10, 10)),
                            add_abilities: vec![
                                Ability::Keyword(Keyword::Trample),
                                Ability::annihilator(2),
                                Ability::Keyword(Keyword::Haste),
                            ],
                            ..Default::default()
                        }),
                    ),
                ]),
            )
            .with_text("When you cast this spell, gain control of target creature until end of turn. Untap that creature. Until end of turn, it has base power and toughness 10/10 and gains trample, annihilator 2, and haste."),
        )
        .with_ability(Ability::annihilator(2))
        .with_keywords(&[Keyword::Trample])
}
