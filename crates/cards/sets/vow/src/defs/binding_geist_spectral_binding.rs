use crate::ids::BINDING_GEIST_SPECTRAL_BINDING;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Binding Geist: Whenever this creature attacks, target creature an opponent controls gets -2/-0 until end of turn.
// Disturb {1}{U} (You may cast this card from your graveyard transformed for its disturb cost.)
// // Spectral Binding: Enchant creature
// Enchanted creature gets -2/-0.
// If Spectral Binding would be put into a graveyard from anywhere, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BINDING_GEIST_SPECTRAL_BINDING,
        "Binding Geist",
        "{2}{U}",
        &["Spirit"],
        3,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::creature().opponent_controls()],
            Effect::pump(0, -2, 0),
        )
        .with_text("Whenever this creature attacks, target creature an opponent controls gets -2/-0 until end of turn."),
    )
    .with_ability(Ability::disturb("{1}{U}"))
    .with_back_face(
        CardDefinition::aura(
            BINDING_GEIST_SPECTRAL_BINDING,
            "Spectral Binding",
            "",
            ObjectFilter::creature(),
        )
        .with_color_indicator(&[Color::Blue])
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: Amount::Fixed(-2),
            toughness: Amount::Fixed(0),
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
