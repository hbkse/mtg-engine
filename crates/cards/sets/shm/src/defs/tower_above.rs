use crate::ids::TOWER_ABOVE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Tower Above: ({2/G} can be paid with any two mana or with {G}. This card's mana value is 6.)
// Until end of turn, target creature gets +4/+4 and gains trample, wither, and "When this creature attacks, target creature blocks it this turn if able."
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TOWER_ABOVE, "Tower Above", "{2/G}{2/G}{2/G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 4, 4),
            Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
            Effect::gain_keyword(Objects::Target(0), Keyword::Wither),
            Effect::gain_ability(
                Objects::Target(0),
                Ability::triggered(
                    Trigger::this_attacks(),
                    vec![TargetSpec::creature()],
                    Effect::must_block(Objects::Target(0), Objects::This),
                )
                .with_text(
                    "When this creature attacks, target creature blocks it this turn if able.",
                ),
            ),
        ]),
    )
}
