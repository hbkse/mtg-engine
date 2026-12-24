use crate::helpers::*;
use crate::ids::ENDLESS_SANDS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Endless Sands: {T}: Add {C}.
// {2}, {T}: Exile target creature you control.
// {4}, {T}, Sacrifice this land: Return each creature card exiled with this land to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::land(ENDLESS_SANDS, "Endless Sands").with_subtypes(&["Desert"])
    .with_ability(Ability::tap_for_mana(ManaType::Colorless))
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![TargetSpec::object(creatures_you_control())],
            Effect::ExileWithSource(Objects::Target(0)),
        )
        .with_text("{2}, {T}: Exile target creature you control."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{4}"), Cost::Tap, Cost::SacrificeThis],
            vec![],
            Effect::PutOntoBattlefield {
                what: Objects::Matching(
                    ObjectFilter::card_in_exile()
                        .exiled_with_source()
                        .with_type(CardType::Creature),
                ),
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
        .with_text("{4}, {T}, Sacrifice this land: Return each creature card exiled with this land to the battlefield under its owner's control."),
    )
}
