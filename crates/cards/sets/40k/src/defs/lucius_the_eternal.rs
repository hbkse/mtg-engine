use crate::ids::LUCIUS_THE_ETERNAL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lucius the Eternal: Haste
// Armour of Shrieking Souls — When Lucius the Eternal dies, exile it and choose target creature an opponent controls. When that creature leaves the battlefield, return this card from exile to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LUCIUS_THE_ETERNAL, "Lucius the Eternal", "{3}{B}{R}", &["Astartes", "Warrior"], 5, 3)
        .legendary()
        .with_keywords(&[Keyword::Haste])
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![TargetSpec::creature().opponent_controls()],
                Effect::seq(vec![
                    Effect::exile(Objects::This).named("exiled"),
                    // Rule 603.7c: about that creature and the card exiled.
                    Effect::delayed(
                        DelayedAt::LeavesBattlefield {
                            target: Objects::Target(0),
                            to_graveyard: true,
                            to_exile: true,
                            elsewhere: true,
                        },
                        Effect::PutOntoBattlefield {
                            what: Objects::Matching(ObjectFilter::card_in_exile().for_any_player().among(Objects::named("exiled"))),
                            owner_controls: true,
                            tapped: false,
                            counters: vec![],
                            under: None,
                            attached_to: None,
                        },
                    ),
                ]),
            )
            .with_text("Armour of Shrieking Souls — When Lucius the Eternal dies, exile it and choose target creature an opponent controls. When that creature leaves the battlefield, return this card from exile to the battlefield under its owner's control."),
        )
}
