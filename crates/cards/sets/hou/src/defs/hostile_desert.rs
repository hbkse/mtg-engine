use crate::helpers::*;
use crate::ids::HOSTILE_DESERT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Hostile Desert: {T}: Add {C}.
// {2}, Exile a land card from your graveyard: This land becomes a 3/4 Elemental creature until end of turn. It's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::land(HOSTILE_DESERT, "Hostile Desert").with_subtypes(&["Desert"])
    .with_ability(Ability::tap_for_mana(ManaType::Colorless))
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::ExileMatching(ObjectFilter::card_in_graveyard().you_own().with_type(CardType::Land)),
            ],
            vec![],
            Effect::until_end_of_turn(
                Objects::This,
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    add_subtypes: strings(&["Elemental"]),
                    set_base_pt: Some((3, 4)),
                    ..Default::default()
                }),
            ),
        )
        .with_text("{2}, Exile a land card from your graveyard: This land becomes a 3/4 Elemental creature until end of turn. It's still a land."),
    )
}
