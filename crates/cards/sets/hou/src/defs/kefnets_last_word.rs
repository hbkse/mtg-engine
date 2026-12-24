use crate::ids::KEFNETS_LAST_WORD;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Kefnet's Last Word: Gain control of target artifact, creature, or enchantment. Lands you control don't untap during your next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(KEFNETS_LAST_WORD, "Kefnet's Last Word", "{2}{U}{U}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().any_type(&[
            CardType::Artifact,
            CardType::Creature,
            CardType::Enchantment,
        ]))],
        Effect::seq(vec![
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: false,
            },
            // Rule 611.2c: a rule change, so it covers lands that arrive later.
            Effect::ForAsLongAs {
                condition: ForAsLongAs::ThroughNextUntapStep(Some(PlayerRef::Controller)),
                effect: Box::new(Effect::player_gets(
                    PlayerRef::Controller,
                    StaticAbility::Restriction {
                        filter: ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .you_control(),
                        restriction: Restriction::DoesntUntap,
                    },
                )),
            },
        ]),
    )
}
