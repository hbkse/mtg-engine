use crate::helpers::*;
use crate::ids::THE_BLACKSTAFF_OF_WATERDEEP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// The Blackstaff of Waterdeep: You may choose not to untap The Blackstaff of Waterdeep during your untap step.
// Animate Walking Statue — {1}{U}, {T}: Another target nontoken artifact you control becomes a 4/4 artifact creature for as long as The Blackstaff of Waterdeep remains tapped. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_BLACKSTAFF_OF_WATERDEEP, "The Blackstaff of Waterdeep", "{U}")
        .legendary()
        // Rule 502.3.
        .with_ability(Ability::Static(StaticAbility::MayChooseNotToUntap))
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{1}{U}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .token(false)
                        .you_control()
                        .other(),
                )],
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
                            set_base_pt: Some((4, 4)),
                            ..Default::default()
                        }),
                        until_end_of_turn: true,
                    }),
                },
            )
            .with_text("Animate Walking Statue — {1}{U}, {T}: Another target nontoken artifact you control becomes a 4/4 artifact creature for as long as The Blackstaff of Waterdeep remains tapped. Activate only as a sorcery."),
        )
}
