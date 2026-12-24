use crate::helpers::*;
use crate::ids::STRAGO_AND_RELM;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ExileUntil, Objects, PlayerRef};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Strago and Relm: Sketch and Lore — {2}{R}, {T}: Target opponent exiles cards from the top of their library until they exile an instant, sorcery, or creature card. You may cast that card without paying its mana cost. If you cast a creature spell this way, it gains haste and "At the beginning of the end step, sacrifice this creature." Activate only as a sorcery.
pub fn card() -> CardDefinition {
    let castable = |zone| {
        ObjectFilter::in_zone(zone).any_type(&[
            CardType::Instant,
            CardType::Sorcery,
            CardType::Creature,
        ])
    };
    // Rule 601.2i: judged on the spell as cast (an Adventure isn't a
    // creature spell, 716.3).
    let creature_spell = || {
        Objects::Matching(
            ObjectFilter::spell()
                .with_type(CardType::Creature)
                .among(Objects::CastThisWay),
        )
    };
    CardDefinition::creature(
        STRAGO_AND_RELM,
        "Strago and Relm",
        "{2}{R}",
        &["Human", "Wizard"],
        1,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{2}{R}"), Cost::Tap],
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::ExileFromTopUntil {
                    player: PlayerRef::Target(0),
                    until: ExileUntil::Matching(castable(FilterZone::Any)),
                    with_source: false,
                }
                .named("exiled"),
                // Rule 608.2g: cast while the ability resolves.
                Effect::may_cast(
                    Objects::Matching(castable(FilterZone::Exile).among(Objects::named("exiled"))),
                    true,
                ),
                // Rule 400.7b: the permanent the spell becomes keeps them.
                gains_keyword_indefinitely(creature_spell(), Keyword::Haste),
                Effect::Continuous {
                    what: creature_spell(),
                    kind: ContinuousEffectKind::GainAbility(Box::new(
                        Ability::triggered(
                            Trigger::step_begins(Step::End, Who::Any),
                            vec![],
                            Effect::sacrifice(Objects::This),
                        )
                        .with_text("At the beginning of the end step, sacrifice this creature."),
                    )),
                    until_end_of_turn: false,
                },
            ]),
        )
        .with_text("Sketch and Lore — {2}{R}, {T}: Target opponent exiles cards from the top of their library until they exile an instant, sorcery, or creature card. You may cast that card without paying its mana cost. If you cast a creature spell this way, it gains haste and \"At the beginning of the end step, sacrifice this creature.\" Activate only as a sorcery."),
    )
}
