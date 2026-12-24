use crate::helpers::*;
use crate::ids::HEDGE_WHISPERER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Haste, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, ForAsLongAs, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Hedge Whisperer: You may choose not to untap this creature during your untap step.
// {3}{G}, {T}, Collect evidence 4: Target land you control becomes a 5/5 green Plant Boar creature with haste for as long as this creature remains tapped. It's still a land. Activate only as a sorcery. (To collect evidence 4, exile cards with total mana value 4 or greater from your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEDGE_WHISPERER,
        "Hedge Whisperer",
        "{G}",
        &["Elf", "Druid", "Detective"],
        0,
        3,
    )
    // Rule 502.3.
    .with_ability(Ability::Static(StaticAbility::MayChooseNotToUntap))
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{3}{G}"), Cost::Tap, Cost::collect_evidence(4)],
            vec![land_you_control()],
            // Rule 611.2b.
            Effect::ForAsLongAs {
                condition: ForAsLongAs::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::permanent().tapped(true),
                },
                effect: Box::new(Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Plant".into(), "Boar".into()],
                        set_colors: Some(vec![Color::Green]),
                        set_base_pt: Some((5, 5)),
                        add_abilities: vec![Ability::Keyword(Haste)],
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                }),
            },
        )
        .with_text("{3}{G}, {T}, Collect evidence 4: Target land you control becomes a 5/5 green Plant Boar creature with haste for as long as this creature remains tapped. It's still a land. Activate only as a sorcery."),
    )
}
