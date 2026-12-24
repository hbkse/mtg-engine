use crate::helpers::*;
use crate::ids::CABARETTI_CONFLUENCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Cabaretti Confluence: Choose three. You may choose the same mode more than once.
// • Create a token that's a copy of target creature you control. It gains haste. Sacrifice it at the beginning of the next end step.
// • Exile target artifact or enchantment.
// • Creatures target player controls get +1/+1 and gain first strike until end of turn.
pub fn card() -> CardDefinition {
    let their_creatures = || Objects::Matching(ObjectFilter::creature().controlled_by_target(0));
    CardDefinition::sorcery(CABARETTI_CONFLUENCE, "Cabaretti Confluence", "{3}{R}{G}{W}")
        .modal_choose(
            3,
            true,
            vec![
                (
                    vec![TargetSpec::creature().you_control()],
                    Effect::seq(vec![
                        token_copy(Objects::Target(0), Default::default()).named("created"),
                        // Rule 611.2a: no duration, so indefinitely.
                        gains_keyword_indefinitely(Objects::named("created"), Keyword::Haste),
                        // Rule 603.7c: "it" is the token this mode created.
                        at_next_end_step(Effect::sacrifice(Objects::named("created"))),
                    ]),
                ),
                (
                    vec![TargetSpec::object(artifact_or_enchantment())],
                    Effect::exile(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::player()],
                    Effect::seq(vec![
                        Effect::pump(their_creatures(), 1, 1),
                        Effect::gain_keyword(their_creatures(), Keyword::FirstStrike),
                    ]),
                ),
            ],
        )
}
