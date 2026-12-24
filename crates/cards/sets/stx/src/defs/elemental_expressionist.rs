use crate::helpers::*;
use crate::ids::ELEMENTAL_EXPRESSIONIST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Elemental Expressionist: Magecraft — Whenever you cast or copy an instant or sorcery spell, choose target creature you control. Until end of turn, it gains "If this creature would leave the battlefield, exile it instead of putting it anywhere else" and "When this creature is put into exile, create a 4/4 blue and red Elemental creature token." (Each instance of that ability triggers separately.)
pub fn card() -> CardDefinition {
    let granted = Ability::triggered(
        Trigger::On(
            EventFilter::new(EventKind::ZoneChange)
                .from(FilterZone::Battlefield)
                .to(FilterZone::Exile)
                .object(ObjectFilter::attached_self()),
        ),
        vec![],
        Effect::create_tokens(token("stx", token_ids::ELEMENTAL_4_4_BLUE_RED), 1),
    )
    .with_text(
        "When this creature is put into exile, create a 4/4 blue and red Elemental creature token.",
    );
    CardDefinition::creature(
        ELEMENTAL_EXPRESSIONIST,
        "Elemental Expressionist",
        "{U/R}{U/R}{U/R}{U/R}",
        &["Orc", "Wizard"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            magecraft(),
            vec![TargetSpec::object(creatures_you_control())],
            Effect::seq(vec![
                Effect::exile_instead_of_leaving(Objects::Target(0)),
                Effect::gain_ability(Objects::Target(0), granted),
            ]),
        )
        .with_text("Magecraft — Whenever you cast or copy an instant or sorcery spell, choose target creature you control. Until end of turn, it gains \"If this creature would leave the battlefield, exile it instead of putting it anywhere else\" and \"When this creature is put into exile, create a 4/4 blue and red Elemental creature token.\""),
    )
}
