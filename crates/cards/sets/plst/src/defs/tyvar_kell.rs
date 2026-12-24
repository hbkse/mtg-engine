use crate::helpers::*;
use crate::ids::TYVAR_KELL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tyvar Kell: Elves you control have "{T}: Add {B}."
// +1: Put a +1/+1 counter on up to one target Elf. Untap it. It gains deathtouch until end of turn.
// 0: Create a 1/1 green Elf Warrior creature token.
// −6: You get an emblem with "Whenever you cast an Elf spell, it gains haste until end of turn and you draw two cards."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(TYVAR_KELL, "Tyvar Kell", "{2}{G}{G}", "Tyvar", 3)
        .legendary()
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::permanent().you_control().subtype("Elf"),
            ability: Box::new(Ability::tap_for_mana(ManaType::Black)),
        }))
        .with_ability(
            Ability::loyalty(
                1,
                vec![TargetSpec::object(ObjectFilter::permanent().subtype("Elf")).optional()],
                Effect::seq(vec![
                    plus_one_counter(Objects::Target(0)),
                    Effect::Untap(Objects::Target(0)),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
                ]),
            )
            .with_text("+1: Put a +1/+1 counter on up to one target Elf. Untap it. It gains deathtouch until end of turn."),
        )
        .with_ability(
            Ability::loyalty(
                0,
                vec![],
                Effect::create_tokens(token("khm", token_ids::ELF_WARRIOR_1_1_GREEN), 1),
            )
            .with_text("0: Create a 1/1 green Elf Warrior creature token."),
        )
        .with_ability(
            Ability::loyalty(
                -6,
                vec![],
                Effect::CreateEmblem {
                    player: PlayerRef::Controller,
                    abilities: vec![
                        Ability::triggered(
                            Trigger::casts(Who::You, ObjectFilter::spell().subtype("Elf")),
                            vec![],
                            Effect::seq(vec![
                                Effect::gain_keyword(Objects::Triggering, Keyword::Haste),
                                Effect::draw(2),
                            ]),
                        )
                        .with_text("Whenever you cast an Elf spell, it gains haste until end of turn and you draw two cards."),
                    ],
                },
            )
            .with_text("−6: You get an emblem with \"Whenever you cast an Elf spell, it gains haste until end of turn and you draw two cards.\""),
        )
}
