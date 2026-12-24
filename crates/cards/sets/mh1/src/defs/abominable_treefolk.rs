use crate::helpers::*;
use crate::ids::ABOMINABLE_TREEFOLK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Abominable Treefolk: Trample
// Abominable Treefolk's power and toughness are each equal to the number of snow permanents you control.
// When this creature enters, tap target creature an opponent controls. That creature doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    let snow = || {
        count(
            ObjectFilter::permanent()
                .supertype(Supertype::Snow)
                .you_control(),
        )
    };
    CardDefinition::creature(ABOMINABLE_TREEFOLK, "Abominable Treefolk", "{2}{G}{U}", &["Treefolk"], 0, 0)
    .with_supertype(Supertype::Snow)
    .star_pt(true, true)
    .with_keywords(&[Keyword::Trample])
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(StaticAbility::CharacteristicPowerToughness {
        power: snow(),
        toughness: snow(),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().opponent_controls())],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), None),
            ]),
        )
        .with_text("When this creature enters, tap target creature an opponent controls. That creature doesn't untap during its controller's next untap step."),
    )
}
