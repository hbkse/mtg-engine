use crate::helpers::*;
use crate::ids::AGILITY_BOBBLEHEAD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Agility Bobblehead: {T}: Add one mana of any color.
// {3}, {T}: Up to X target creatures you control each gain haste until end of turn and can't be blocked this turn except by creatures with haste, where X is the number of Bobbleheads you control as you activate this ability.
pub fn card() -> CardDefinition {
    let bobbleheads = count(
        ObjectFilter::permanent()
            .subtype("Bobblehead")
            .you_control(),
    );
    CardDefinition::artifact(AGILITY_BOBBLEHEAD, "Agility Bobblehead", "{3}").with_subtypes(&["Bobblehead"]).with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
.with_ability(
    Ability::activated(
        vec![mana("{3}"), Cost::Tap],
        // Rules 601.2c / 602.2b: the most targets is counted as it's
        // activated.
        vec![TargetSpec::creature().you_control().up_to(bobbleheads)],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::EachTarget, Keyword::Haste),
            Effect::restrict(
                Objects::EachTarget,
                Restriction::CantBeBlockedBy(ObjectFilter::creature().without_keyword(Keyword::Haste)),
            ),
        ]),
    )
    .with_text("{3}, {T}: Up to X target creatures you control each gain haste until end of turn and can't be blocked this turn except by creatures with haste, where X is the number of Bobbleheads you control as you activate this ability."),
)
}
