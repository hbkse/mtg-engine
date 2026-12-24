use crate::helpers::count;
use crate::ids::DAKKON_SHADOW_SLAYER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Dakkon, Shadow Slayer: Dakkon enters with a number of loyalty counters on him equal to the number of lands you control.
// +1: Surveil 2.
// −3: Exile target creature.
// −6: You may put an artifact card from your hand or graveyard onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        DAKKON_SHADOW_SLAYER,
        "Dakkon, Shadow Slayer",
        "{W}{U}{B}",
        "Dakkon",
        0,
    )
    .legendary()
    // Rule 614.1c, beside the printed loyalty of 0 (306.5b).
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::Loyalty,
        count: count(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        ),
        condition: None,
    }))
    .with_ability(Ability::loyalty(1, vec![], Effect::surveil(2)).with_text("+1: Surveil 2."))
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::creature()],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("−3: Exile target creature."),
    )
    .with_ability(
        Ability::loyalty(
            -6,
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandAndGraveyard,
                filter: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text(
            "−6: You may put an artifact card from your hand or graveyard onto the battlefield.",
        ),
    )
}
