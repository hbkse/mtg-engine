use crate::helpers::*;
use crate::ids::BLADEWINGS_THRALL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bladewing's Thrall: This creature has flying as long as you control a Dragon.
// When a Dragon enters, you may return this card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLADEWINGS_THRALL,
        "Bladewing's Thrall",
        "{2}{B}{B}",
        &["Zombie"],
        3,
        3,
    )
    .with_ability(self_static(
        you_control_one(of_type("Dragon")),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        },
    ))
    .with_ability(
        Ability::triggered_from_graveyard(
            Trigger::enters(of_type("Dragon")),
            None,
            vec![],
            may(Effect::put_onto_battlefield(Objects::This)),
        )
        .with_text("When a Dragon enters, you may return this card from your graveyard to the battlefield."),
    )
}
