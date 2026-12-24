use crate::helpers::*;
use crate::ids::CRYSTAL_FRAGMENTS_SUMMON_ALEXANDER;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Crystal Fragments: Equipped creature gets +1/+1.
// {5}{W}{W}: Exile this Equipment, then return it to the battlefield transformed under its owner's control. Activate only as a sorcery.
// Equip {1}
// // Summon: Alexander: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I, II — Prevent all damage that would be dealt to creatures you control this turn.
// III — Tap all creatures your opponents control.
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::equipment(
        CRYSTAL_FRAGMENTS_SUMMON_ALEXANDER,
        "Crystal Fragments",
        "{W}",
        "{1}",
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{5}{W}{W}")],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::This).named("exiled"),
                Effect::put_onto_battlefield_transformed(Objects::named("exiled"), PlayerRef::OwnerOfThis, None),
            ]),
        )
        .with_text("{5}{W}{W}: Exile this Equipment, then return it to the battlefield transformed under its owner's control. Activate only as a sorcery."),
    )
    .with_back_face(
        CardDefinition::saga(
            CRYSTAL_FRAGMENTS_SUMMON_ALEXANDER,
            "Summon: Alexander",
            "",
        )
        .also_type(CardType::Creature)
        .with_subtypes(&["Saga", "Construct"])
        .with_pt(4, 3)
        .with_color_indicator(&[Color::White])
        .with_keywords(&[Flying])
        .with_ability(
            Ability::chapter(
                &[1, 2],
                vec![],
                // Rule 615.1a: judged as the damage would be dealt.
                Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
                        combat: None,
                        to: Some(creatures_you_control()),
                        to_player: None,
                        from: None,
                        amount: Default::default(),
                        then: None,
                    })]),
            )
            .with_text("I, II — Prevent all damage that would be dealt to creatures you control this turn."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::Tap(Objects::Matching(opponents_creatures())),
            )
            .with_text("III — Tap all creatures your opponents control."),
        ),
    )
}
