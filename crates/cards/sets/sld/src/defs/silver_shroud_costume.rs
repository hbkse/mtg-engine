use crate::helpers::*;
use crate::ids::SILVER_SHROUD_COSTUME;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Silver Shroud Costume: Flash
// When this Equipment enters, attach it to target creature you control. That creature gains shroud until end of turn. (It can't be the target of spells or abilities.)
// Equipped creature can't be blocked.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SILVER_SHROUD_COSTUME, "Silver Shroud Costume", "{2}", "{3}")
.with_keywords(&[Keyword::Flash])
.with_ability(
    Ability::triggered(
        Trigger::this_enters(),
        vec![TargetSpec::object(creatures_you_control())],
        Effect::seq(vec![
            Effect::Attach { what: Objects::This, to: Objects::Target(0) },
            Effect::gain_keyword(Objects::Target(0), Keyword::Shroud),
        ]),
    )
    .with_text("When this Equipment enters, attach it to target creature you control. That creature gains shroud until end of turn. (It can't be the target of spells or abilities.)"),
)
.with_ability(Ability::Static(StaticAbility::Restriction {
    filter: ObjectFilter::attached(),
    restriction: Restriction::CantBeBlocked,
}))
}
