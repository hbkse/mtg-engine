use crate::ids::DISTRACTING_GEIST_CLEVER_DISTRACTION;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Distracting Geist: Whenever this creature attacks, tap target creature defending player controls.
// Disturb {4}{W} (You may cast this card from your graveyard transformed for its disturb cost.)
// // Clever Distraction: Enchant creature
// Enchanted creature has "Whenever this creature attacks, tap target creature defending player controls."
// If Clever Distraction would be put into a graveyard from anywhere, exile it instead.
pub fn card() -> CardDefinition {
    let tap = || {
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
            )],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("Whenever this creature attacks, tap target creature defending player controls.")
    };
    CardDefinition::creature(
        DISTRACTING_GEIST_CLEVER_DISTRACTION,
        "Distracting Geist",
        "{2}{W}",
        &["Spirit"],
        2,
        1,
    )
    .with_ability(tap())
    .with_ability(Ability::disturb("{4}{W}"))
    .with_back_face(
        CardDefinition::aura(
            DISTRACTING_GEIST_CLEVER_DISTRACTION,
            "Clever Distraction",
            "",
            ObjectFilter::creature(),
        )
        .with_color_indicator(&[Color::White])
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(tap()),
        }))
        // Rule 614.1a: from anywhere, the stack included.
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: ObjectFilter::in_zone(FilterZone::Any).this(),
            },
            instead: Instead::Exile,
        })),
    )
}
