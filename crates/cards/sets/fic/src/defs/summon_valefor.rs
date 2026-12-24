use crate::helpers::*;
use crate::ids::SUMMON_VALEFOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Summon: Valefor: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
// I — Sonic Wings — Each opponent chooses a creature with the greatest mana value among creatures they control. Return those creatures to their owners' hands.
// II, III, IV — Tap up to one target creature and put a stun counter on it.
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::saga(SUMMON_VALEFOR, "Summon: Valefor", "{4}{U}")
        .also_type(CardType::Creature)
        .with_subtypes(&["Saga", "Drake"])
        .with_pt(5, 4)
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::seq(vec![
                    // Rules 101.4 / 608.2d: each opponent chooses, then the
                    // chosen creatures return at once.
                    Effect::ForEachPlayer {
                        players: PlayerRef::EachOpponent,
                        effect: Box::new(Effect::choose_objects(
                            PlayerRef::ThatPlayer,
                            ObjectFilter::creature()
                                .controlled_by_that_player()
                                .greatest_mana_value_among_its_controllers(
                                    ObjectFilter::creature(),
                                ),
                            1,
                        )),
                    }
                    .named("chosen"),
                    Effect::ReturnToHand(Objects::named("chosen")),
                ]),
            )
            .with_text("I — Sonic Wings — Each opponent chooses a creature with the greatest mana value among creatures they control. Return those creatures to their owners' hands."),
        )
        .with_ability(
            Ability::chapter(
                &[2, 3, 4],
                vec![TargetSpec::creature().optional()],
                tap_and_stun(Objects::Target(0)),
            )
            .with_text("II, III, IV — Tap up to one target creature and put a stun counter on it."),
        )
        .with_keywords(&[Keyword::Flying])
}
