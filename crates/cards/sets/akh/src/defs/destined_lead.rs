use crate::ids::DESTINED_LEAD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;
// Destined // Lead
// Destined ({1}{B}, Instant): Target creature gets +1/+0 and gains indestructible until end of turn.
// Lead ({3}{G}, Sorcery): Aftermath (Cast this spell only from your graveyard. Then exile it.) All creatures able to block target creature this turn do so.
pub fn card() -> CardDefinition {
    let id = DESTINED_LEAD;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Destined", "{1}{B}").spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, 1, 0),
                Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
            ]),
        ),
        CardDefinition::sorcery(id, "Lead", "{3}{G}")
            .with_ability(Ability::aftermath())
            .spell(
                vec![TargetSpec::creature()],
                Effect::must_block(
                    Objects::Matching(ObjectFilter::creature()),
                    Objects::Target(0),
                ),
            ),
    )
}
