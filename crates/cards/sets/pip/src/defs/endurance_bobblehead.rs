use crate::helpers::*;
use crate::ids::ENDURANCE_BOBBLEHEAD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Endurance Bobblehead: {T}: Add one mana of any color.
// {3}, {T}: Up to X target creatures you control get +1/+0 and gain indestructible until end of turn, where X is the number of Bobbleheads you control as you activate this ability. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    let bobbleheads = count(
        ObjectFilter::permanent()
            .subtype("Bobblehead")
            .you_control(),
    );
    CardDefinition::artifact(ENDURANCE_BOBBLEHEAD, "Endurance Bobblehead", "{3}").with_subtypes(&["Bobblehead"]).with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
.with_ability(
    Ability::activated_sorcery(
        vec![mana("{3}"), Cost::Tap],
        // Rules 601.2c / 602.2b: the most targets is counted as it's
        // activated.
        vec![TargetSpec::creature().you_control().up_to(bobbleheads)],
        Effect::seq(vec![
            Effect::pump(Objects::EachTarget, 1, 0),
            Effect::gain_keyword(Objects::EachTarget, Keyword::Indestructible),
        ]),
    )
    .with_text("{3}, {T}: Up to X target creatures you control get +1/+0 and gain indestructible until end of turn, where X is the number of Bobbleheads you control as you activate this ability. Activate only as a sorcery."),
)
}
