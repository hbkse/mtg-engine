use crate::helpers::*;
use crate::ids::DIRGUR_FOCUSMAGE_BRAINGEYSER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Dirgur Focusmage: Instant and sorcery spells you cast cost {1} less to cast.
// Whenever you cast an instant or sorcery spell with mana value 5 or greater from your hand, this creature becomes prepared.
// // Braingeyser: Target player draws X cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DIRGUR_FOCUSMAGE_BRAINGEYSER, "Dirgur Focusmage", "{2}{U}", &["Djinn", "Monk"], 1, 4)
        .with_ability(Ability::Static(StaticAbility::CostReduction {
            spells: instant_or_sorcery_spell(),
            amount: 1,
            per: None,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(instant_or_sorcery_spell().min_mana_value(5).cast_from_hand()),
                vec![],
                Effect::BecomePrepared(Objects::This),
            )
            .with_text("Whenever you cast an instant or sorcery spell with mana value 5 or greater from your hand, this creature becomes prepared."),
        )
        .with_prepare_spell(CardDefinition::sorcery(DIRGUR_FOCUSMAGE_BRAINGEYSER, "Braingeyser", "{X}{U}{U}").spell(
            vec![TargetSpec::player()],
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::X,
            },
        ))
}
