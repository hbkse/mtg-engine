use crate::ids::ONDU_SPIRITDANCER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ondu Spiritdancer: Whenever an enchantment you control enters, you may create a token that's a copy of it. Do this only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ONDU_SPIRITDANCER,
        "Ondu Spiritdancer",
        "{4}{W}",
        &["Kor", "Cleric"],
        3,
        3,
    )
    .with_ability(
        // Rule 603.2h: it doesn't trigger once the copy was made this turn.
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Enchantment)
                    .you_control(),
            ),
            vec![],
            Effect::Optional {
                // Recorded as the copy is made, so the copy entering
                // doesn't trigger it again.
                effect: Box::new(Effect::seq(vec![
                    Effect::DoneOnceThisTurn,
                    Effect::CreateTokenCopies {
                        attached_to: None,
                        tapped: false,
                        of: Objects::Triggering,
                        count: 1.into(),
                        extra: vec![],
                        extra_subtypes: vec![],
                        player: None,
                        except: Default::default(),
},
                ])),
            },
        )
        .do_only_once_each_turn()
        .with_text("Whenever an enchantment you control enters, you may create a token that's a copy of it. Do this only once each turn."),
    )
}
